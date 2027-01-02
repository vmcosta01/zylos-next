//! Livro de evidências do gateway (F14.4–14.5): cada chamada de ferramenta vira uma
//! entrada assinada (Ed25519) e encadeada no SQLite, que sobrevive a reinício.
//!
//! - Banco: `ZYLOS_EVIDENCIAS_DB`, senão `~/.zylos/evidencias.db`.
//! - Chave de assinatura: no cofre (`zylos-vault`, `~/.zylos/cofre.db`, AES-256-GCM).
//!   A senha do cofre vem de `ZYLOS_COFRE_SENHA`; sem ela, o gateway gera uma e grava em
//!   `~/.zylos/cofre.senha` (modo 0600 no Unix).
//! - Os valores guardados no cofre também entram no egress: nunca saem numa chamada.
//! - Troca de chave: a entrada `rotacao_chave` traz a chave anterior, a nova e a assinatura
//!   da anterior sobre a nova; a verificação aceita as duas.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use async_trait::async_trait;
use chrono::Utc;
use serde_json::json;
use zylos_agente::governanca::{Evidencia, Livro, RegistroChamada};
use zylos_evidence_ledger::{
    cabeca::{emitir, para_jsonl},
    fatos::{digest as digest_fato, Fato},
    mensagem_rotacao, AppendRequest, EvidenceLedger, LedgerEntry, LedgerKeys, ROTACAO_CHAVE,
};

/// Nome da chave de assinatura dentro do cofre.
/// F54.3: arquivo (na pasta de dados) com os recibos de saída gravados antes de cada envio.
pub const RECIBOS_SAIDA: &str = zylos_egress::recibo::ARQUIVO;

/// Onde o espelhamento dos recibos de saída parou (ver `espelhar_recibos_saida_desde`).
#[derive(Debug, Default, Clone)]
pub struct CursorRecibos {
    /// Último `seq` já copiado; `None` até a primeira passada.
    pub ultimo_seq: Option<u64>,
    /// Tamanho do arquivo na última leitura.
    pub tamanho: u64,
}
pub const CHAVE_NO_COFRE: &str = "livro.chave_assinatura";
/// Tipo das entradas de chamada de ferramenta.
pub const CHAMADA_FERRAMENTA: &str = "chamada_ferramenta";

pub struct LivroGateway {
    pub ledger: EvidenceLedger,
    chaves: RwLock<Arc<LedgerKeys>>,
    /// Um `append` por vez: a sequência e o elo vêm da última entrada.
    trava: tokio::sync::Mutex<()>,
    cofre: Option<PathBuf>,
    senha: Option<String>,
    /// Os valores guardados no cofre (só o hash), para o egress.
    pub segredos_do_cofre: zylos_egress::varredura::Segredos,
    /// Chamado quando o egress barra uma chamada com segredo (F21.7): vira incidente do SOAR.
    ao_barrar_segredo: std::sync::OnceLock<AoBarrar>,
    /// Caminho do arquivo de cabeças fora do banco (None em `abrir` e `em_memoria`).
    cabecas: Option<PathBuf>,
}

/// O aviso de segredo barrado (ver [`LivroGateway::ao_barrar_segredo`]).
pub type AoBarrar = Arc<dyn Fn(&RegistroChamada) + Send + Sync>;

impl LivroGateway {
    pub async fn abrir(banco: &str, chaves: LedgerKeys) -> Result<Self, String> {
        let ledger = EvidenceLedger::open(banco)
            .await
            .map_err(|e| format!("livro de evidências: {e}"))?;
        Ok(Self {
            ledger,
            chaves: RwLock::new(Arc::new(chaves)),
            trava: tokio::sync::Mutex::new(()),
            cofre: None,
            senha: None,
            segredos_do_cofre: Default::default(),
            ao_barrar_segredo: std::sync::OnceLock::new(),
            cabecas: None,
        })
    }

    /// Liga o aviso de segredo barrado pelo egress (uma vez; o gateway liga ao SOAR).
    pub fn ao_barrar_segredo(&self, f: AoBarrar) {
        let _ = self.ao_barrar_segredo.set(f);
    }

    // peça solta: livro dos testes de integração
    /// Só para testes e para quem desliga a persistência.
    pub async fn em_memoria() -> Self {
        Self::abrir(":memory:", LedgerKeys::generate())
            .await
            .expect("sqlite em memória")
    }

    /// Abre o livro e o cofre do ambiente. Os valores guardados no cofre ficam em
    /// [`Self::segredos_do_cofre`], para o egress.
    pub async fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let casa = zylos_pensar::casa_zylos(ambiente);
        let banco = match ambiente("ZYLOS_EVIDENCIAS_DB").filter(|v| !v.trim().is_empty()) {
            Some(v) => PathBuf::from(v),
            None => casa.join("evidencias.db"),
        };
        if let Some(p) = banco.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        let cofre = ambiente("ZYLOS_COFRE_DB")
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| casa.join("cofre.db"));
        let senha = match ambiente("ZYLOS_COFRE_SENHA").filter(|v| !v.is_empty()) {
            Some(s) => s,
            None => senha_do_arquivo(&casa.join("cofre.senha"))?,
        };
        let (chaves, valores) = chave_do_cofre(&cofre, &senha)?;
        let mut livro = Self::abrir(&banco.to_string_lossy(), chaves).await?;
        livro.cofre = Some(cofre);
        livro.senha = Some(senha);
        for v in &valores {
            livro.segredos_do_cofre.acrescentar(v);
        }
        let cabecas = ambiente("ZYLOS_LIVRO_CABECAS")
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| casa.join("evidencias.cabecas.jsonl"));
        if let Some(p) = cabecas.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        livro.cabecas = Some(cabecas);
        Ok(livro)
    }

    pub fn chave_publica(&self) -> String {
        self.chaves_atuais().public_hex()
    }

    fn chaves_atuais(&self) -> Arc<LedgerKeys> {
        self.chaves
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub async fn anexar(&self, pedido: AppendRequest) -> Result<LedgerEntry, String> {
        let _vez = self.trava.lock().await;
        let chaves = self.chaves_atuais();
        let entrada = self
            .ledger
            .append(&pedido, &chaves)
            .await
            .map_err(|e| e.to_string())?;
        self.gravar_cabeca(&chaves, &entrada);
        Ok(entrada)
    }

    /// F54.3: copia para o livro os recibos de saída do JSONL que ainda não estão nele
    /// (um por recibo), sem lembrar nada entre chamadas.
    #[cfg(test)]
    pub async fn espelhar_recibos_saida(&self, caminho: &std::path::Path) -> Result<usize, String> {
        self.espelhar_recibos_saida_desde(caminho, &mut CursorRecibos::default())
            .await
    }

    /// F54.3: copia para o livro os recibos de saída do JSONL que ainda não estão nele
    /// (um por recibo, marcado `recibo:<hash>`). Confere a cadeia antes; cadeia quebrada = erro,
    /// nada é copiado. Devolve quantos entraram.
    ///
    /// Lembra entre chamadas o tamanho do arquivo e o último `seq` copiado: arquivo sem mudança
    /// não é relido, e só a primeira chamada consulta o livro para saber o que já estava lá.
    pub async fn espelhar_recibos_saida_desde(
        &self,
        caminho: &std::path::Path,
        cursor: &mut CursorRecibos,
    ) -> Result<usize, String> {
        let Ok(meta) = std::fs::metadata(caminho) else {
            return Ok(0);
        };
        if cursor.ultimo_seq.is_some() && meta.len() == cursor.tamanho {
            return Ok(0);
        }

        let conteudo =
            std::fs::read_to_string(caminho).map_err(|e| format!("erro ao ler arquivo: {}", e))?;
        let recibos = zylos_egress::recibo::ler_jsonl(&conteudo)?;
        zylos_egress::recibo::verificar_cadeia(&recibos)?;

        // Coletar tags já espelhadas (só na primeira vez; depois vale o cursor)
        let mut tags_existentes = std::collections::HashSet::new();
        let mut offset = 0;
        while cursor.ultimo_seq.is_none() {
            let entradas = self
                .ledger
                .list_by_tag("recibo_saida", offset, 500)
                .await
                .map_err(|e| format!("erro ao listar entradas: {}", e))?;
            if entradas.is_empty() {
                break;
            }
            for entrada in &entradas {
                for tag in &entrada.tags {
                    if tag.starts_with("recibo:") {
                        tags_existentes.insert(tag.clone());
                    }
                }
            }
            offset += entradas.len() as u64;
        }

        // Espelhar recibos novos na ordem de seq
        let mut espelhados = 0;
        let mut recibos_ordenados = recibos;
        recibos_ordenados.sort_by_key(|r| r.seq);

        let desde = cursor.ultimo_seq;
        for recibo in recibos_ordenados {
            let tag = format!("recibo:{}", recibo.hash);
            let ja_copiado = match desde {
                Some(seq) => recibo.seq <= seq,
                None => tags_existentes.contains(&tag),
            };
            if ja_copiado {
                cursor.ultimo_seq = Some(cursor.ultimo_seq.unwrap_or(0).max(recibo.seq));
                continue;
            }

            let payload = serde_json::to_value(&recibo)
                .map_err(|e| format!("erro ao serializar recibo: {}", e))?;

            let pedido = AppendRequest {
                evidence_type: "recibo_saida".into(),
                actor: "zylos-egress".into(),
                description: format!("saída {} bytes para {}", recibo.bytes, recibo.destino),
                payload,
                tags: vec!["recibo_saida".into(), tag],
            };

            self.anexar(pedido).await?;
            espelhados += 1;
            cursor.ultimo_seq = Some(cursor.ultimo_seq.unwrap_or(0).max(recibo.seq));
        }
        cursor.ultimo_seq.get_or_insert(0);
        cursor.tamanho = meta.len();

        Ok(espelhados)
    }

    /// Troca a chave de assinatura: a anterior assina a nova, a rotação entra no livro
    /// (assinada pela nova) e a nova vai para o cofre.
    pub async fn rotacionar(&self) -> Result<LedgerEntry, String> {
        let _vez = self.trava.lock().await;
        let anterior = self.chaves_atuais();
        let nova = LedgerKeys::generate();
        let prova = anterior.sign(&mensagem_rotacao(&nova.public_hex()));
        let cofre = self.cofre.clone();
        let senha = self.senha.clone();
        if let (Some(cofre), Some(senha)) = (&cofre, &senha) {
            let v = zylos_vault::Vault::open(cofre, senha).map_err(|e| format!("cofre: {e}"))?;
            v.store_secret(
                CHAVE_NO_COFRE,
                nova.secret_hex().as_bytes(),
                &["livro"],
                "gateway",
            )
            .map_err(|e| format!("cofre: {e}"))?;
        }
        let pedido = AppendRequest {
            evidence_type: ROTACAO_CHAVE.into(),
            actor: "gateway".into(),
            description: "troca da chave de assinatura do livro".into(),
            payload: json!({
                "anterior": anterior.public_hex(),
                "nova": nova.public_hex(),
                "assinatura_anterior": prova,
            }),
            tags: vec![],
        };
        let e = match self.ledger.append(&pedido, &nova).await {
            Ok(e) => e,
            Err(e) => {
                // O cofre já tem a nova; sem a entrada no livro, a próxima subida
                // abriria com a chave errada. Devolve a anterior e avisa se falhar.
                let erro = match (&cofre, &senha) {
                    (Some(cofre), Some(senha)) => {
                        let v = zylos_vault::Vault::open(cofre, senha);
                        match v {
                            Ok(v) => v.store_secret(
                                CHAVE_NO_COFRE,
                                anterior.secret_hex().as_bytes(),
                                &["livro"],
                                "gateway",
                            ),
                            Err(e) => Err(e),
                        }
                    }
                    _ => Ok(()),
                };
                return Err(match erro {
                    Ok(()) => e.to_string(),
                    Err(e2) => format!(
                        "{e}; e não deu para regravá-la no cofre: {e2} — o livro pode não abrir com a chave certa na próxima subida"
                    ),
                });
            }
        };
        self.gravar_cabeca(&nova, &e);
        *self.chaves.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(nova);
        Ok(e)
    }

    /// Grava a cabeça no arquivo JSONL, se configurado. Falha vira aviso e não derruba a operação.
    fn gravar_cabeca(&self, chaves_usadas: &LedgerKeys, entrada: &LedgerEntry) {
        let Some(ref caminho) = self.cabecas else {
            return;
        };
        let cabeca = emitir(chaves_usadas, entrada, Utc::now());
        // O arquivo nasce só para o dono; o anexo não muda a permissão de um que já existe.
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let _ = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .mode(0o600)
                .open(caminho);
        }
        if let Err(e) = zylos_egress::jsonl::anexar_linhas(caminho, &[para_jsonl(&cabeca)]) {
            tracing::error!(erro = %e, "falha ao gravar cabeça de evidência: o livro segue, mas sem recibo externo deste ponto");
        }
    }
}

#[async_trait]
impl Livro for LivroGateway {
    async fn registrar(&self, r: RegistroChamada) -> Result<Evidencia, String> {
        let barrou_segredo = r.veredito_egress == "bloquear"
            && r.achados.iter().any(|a| a == "segredo" || a == "chave_api");
        if barrou_segredo {
            if let Some(f) = self.ao_barrar_segredo.get() {
                f(&r);
            }
        }
        let mut payload = serde_json::to_value(&r).map_err(|e| e.to_string())?;
        // O digest do fato (F39.58): o mesmo fato que o recibo cita, para o verificador
        // conferir o livro sem o gateway.
        let fato = Fato {
            tipo: CHAMADA_FERRAMENTA.into(),
            conteudo: payload.clone(),
            certeza: None,
        };
        let digest = digest_fato(&fato);
        if let serde_json::Value::Object(mapa) = &mut payload {
            mapa.insert("fato".into(), serde_json::Value::String(digest.clone()));
        }
        let e = self
            .anexar(AppendRequest {
                evidence_type: CHAMADA_FERRAMENTA.into(),
                actor: r.bot.clone(),
                description: format!("{} (passo {})", r.ferramenta, r.passo),
                payload,
                tags: vec![r.execucao_id.clone()],
            })
            .await?;
        Ok(Evidencia {
            id: e.id,
            hash: e.entry_hash,
            fato: Some(digest),
        })
    }
}

pub(crate) fn senha_do_arquivo(arquivo: &Path) -> Result<String, String> {
    if let Ok(s) = std::fs::read_to_string(arquivo) {
        if !s.trim().is_empty() {
            return Ok(s.trim().to_string());
        }
    }
    if let Some(p) = arquivo.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let mut bytes = [0u8; 32];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut bytes);
    let senha = hex::encode(bytes);
    gravar_privado(arquivo, &senha).map_err(|e| format!("{}: {e}", arquivo.display()))?;
    Ok(senha)
}

#[cfg(unix)]
fn gravar_privado(arquivo: &Path, conteudo: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(arquivo)?;
    f.write_all(conteudo.as_bytes())
}

#[cfg(not(unix))]
fn gravar_privado(arquivo: &Path, conteudo: &str) -> std::io::Result<()> {
    // No Windows o perfil do usuário já é privado por ACL.
    std::fs::write(arquivo, conteudo)
}

/// Lê (ou cria) a chave de assinatura no cofre e devolve todos os valores guardados lá.
fn chave_do_cofre(cofre: &Path, senha: &str) -> Result<(LedgerKeys, Vec<String>), String> {
    if let Some(p) = cofre.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    let v = zylos_vault::Vault::open(cofre, senha).map_err(|e| format!("cofre: {e}"))?;
    let chaves = match v
        .retrieve_secret(CHAVE_NO_COFRE, "gateway")
        .map_err(|e| format!("cofre: {e}"))?
    {
        Some(b) => LedgerKeys::from_secret_hex(&String::from_utf8_lossy(&b))
            .map_err(|e| format!("chave do livro no cofre: {e}"))?,
        None => {
            let k = LedgerKeys::generate();
            v.store_secret(
                CHAVE_NO_COFRE,
                k.secret_hex().as_bytes(),
                &["livro"],
                "gateway",
            )
            .map_err(|e| format!("cofre: {e}"))?;
            k
        }
    };
    let mut valores = Vec::new();
    for entrada in v.list_keys(None).map_err(|e| format!("cofre: {e}"))? {
        if let Ok(Some(b)) = v.retrieve_secret(&entrada.key, "egress") {
            if let Ok(s) = String::from_utf8(b) {
                valores.push(s);
            }
        }
    }
    Ok((chaves, valores))
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_evidence_ledger::verificar_cadeia;

    fn registro(passo: u32) -> RegistroChamada {
        RegistroChamada {
            execucao_id: "ex-1".into(),
            bot: "ana".into(),
            passo,
            ferramenta: "notas.anotar".into(),
            id_chamada: format!("c{passo}"),
            hash_argumentos: "a".repeat(64),
            hash_resultado: "b".repeat(64),
            erro: false,
            veredito_egress: "liberar".into(),
            achados: vec![],
            injecao_suspeita: false,
            aprovacao_passo: None,
            aprovado_por: None,
            tenant: None,
            dono: None,
            instante: chrono::Utc::now(),
            segredos: Vec::new(),
            detalhe: None,
            custo_execucao_usd: None,
        }
    }

    fn ambiente(casa: &Path) -> impl Fn(&str) -> Option<String> + '_ {
        move |k| match k {
            "HOME" => Some(casa.to_string_lossy().into_owned()),
            _ => None,
        }
    }

    #[tokio::test]
    async fn sobrevive_a_reinicio_com_a_mesma_chave_e_cadeia_valida() {
        let d = tempfile::tempdir().unwrap();
        let amb = ambiente(d.path());
        let l = LivroGateway::do_ambiente(&amb).await.unwrap();
        let chave = l.chave_publica();
        l.registrar(registro(1)).await.unwrap();
        l.registrar(registro(2)).await.unwrap();
        drop(l);

        let senha = d.path().join(".zylos/cofre.senha");
        assert!(senha.exists());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(&senha).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo, 0o600);
        }

        let l = LivroGateway::do_ambiente(&amb).await.unwrap();
        assert_eq!(l.chave_publica(), chave, "a chave tem de voltar do cofre");
        assert_eq!(
            l.segredos_do_cofre.len(),
            1,
            "a chave do livro vai para o egress"
        );
        l.registrar(registro(3)).await.unwrap();
        let todas = l.ledger.list_entries(0, 100).await.unwrap();
        assert_eq!(todas.len(), 3);
        let r = verificar_cadeia(&todas, &chave);
        assert!(r.iter().all(|v| v.valid), "{r:?}");
        let da_execucao = l.ledger.list_by_tag("ex-1", 0, 10).await.unwrap();
        assert_eq!(da_execucao.len(), 3);
    }

    #[tokio::test]
    async fn concorrencia_nao_quebra_a_sequencia() {
        let l = Arc::new(LivroGateway::em_memoria().await);
        let mut h = Vec::new();
        for i in 0..20 {
            let l = l.clone();
            h.push(tokio::spawn(async move { l.registrar(registro(i)).await }));
        }
        for x in h {
            x.await.unwrap().unwrap();
        }
        let todas = l.ledger.list_entries(0, 100).await.unwrap();
        assert_eq!(todas.len(), 20);
        assert!(verificar_cadeia(&todas, &l.chave_publica())
            .iter()
            .all(|v| v.valid));
    }

    #[tokio::test]
    async fn rotacao_mantem_a_cadeia_verificavel() {
        let d = tempfile::tempdir().unwrap();
        let amb = ambiente(d.path());
        let l = LivroGateway::do_ambiente(&amb).await.unwrap();
        let antiga = l.chave_publica();
        l.registrar(registro(1)).await.unwrap();
        l.rotacionar().await.unwrap();
        let nova = l.chave_publica();
        assert_ne!(antiga, nova);
        l.registrar(registro(2)).await.unwrap();
        let todas = l.ledger.list_entries(0, 100).await.unwrap();
        let r = verificar_cadeia(&todas, &nova);
        assert!(r.iter().all(|v| v.valid), "{r:?}");
        drop(l);
        // A nova chave ficou no cofre.
        let l = LivroGateway::do_ambiente(&amb).await.unwrap();
        assert_eq!(l.chave_publica(), nova);
    }

    #[tokio::test]
    async fn adulterar_o_banco_aparece_na_verificacao() {
        let d = tempfile::tempdir().unwrap();
        let banco = d.path().join("ev.db");
        let l = LivroGateway::abrir(&banco.to_string_lossy(), LedgerKeys::generate())
            .await
            .unwrap();
        let chave = l.chave_publica();
        l.registrar(registro(1)).await.unwrap();
        l.registrar(registro(2)).await.unwrap();
        drop(l);
        let c = rusqlite::Connection::open(&banco).unwrap();
        c.execute(
            "UPDATE ledger_entries SET payload = replace(payload, 'notas.anotar', 'email.enviar') WHERE sequence = 0",
            [],
        )
        .unwrap();
        drop(c);
        let l = LivroGateway::abrir(&banco.to_string_lossy(), LedgerKeys::generate())
            .await
            .unwrap();
        let todas = l.ledger.list_entries(0, 100).await.unwrap();
        let r = verificar_cadeia(&todas, &chave);
        assert!(!r[0].valid);
        assert!(r[0]
            .checks
            .iter()
            .any(|c| c.name == "payload_hash" && !c.passed));
        assert!(r[1].valid);
    }

    /// F39.56: cada anexo grava uma cabeça assinada fora do banco, que confere com o livro.
    #[tokio::test]
    async fn cabecas_gravadas_e_conferidas() {
        use zylos_evidence_ledger::cabeca::{conferir_cabecas, ler_jsonl};
        let d = tempfile::tempdir().unwrap();
        let amb = ambiente(d.path());
        let l = LivroGateway::do_ambiente(&amb).await.unwrap();
        for passo in 1..=3 {
            l.registrar(registro(passo)).await.unwrap();
        }
        let caminho = d.path().join(".zylos/evidencias.cabecas.jsonl");
        let cabecas = ler_jsonl(&std::fs::read_to_string(&caminho).unwrap()).unwrap();
        assert_eq!(cabecas.len(), 3);
        let todas = l.ledger.list_entries(0, 100).await.unwrap();
        assert!(conferir_cabecas(&todas, &l.chave_publica(), &cabecas).is_empty());
        // Livro "cortado" (só as duas primeiras): a última cabeça acusa.
        assert!(!conferir_cabecas(&todas[..2], &l.chave_publica(), &cabecas).is_empty());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = std::fs::metadata(&caminho).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo, 0o600);
        }
    }

    use zylos_egress::recibo::{
        antes_de_enviar, Consentimento, Destino, LivroArquivo, TipoDestino,
    };

    #[tokio::test]
    async fn espelhar_com_cursor_so_copia_o_novo() {
        let dir = tempfile::tempdir().unwrap();
        let caminho = dir.path().join(RECIBOS_SAIDA);
        let destino = Destino::de_url(TipoDestino::Conector, "https://conector.exemplo.invalid/x");
        let cons = Consentimento::Configuracao {
            chave: "teste".into(),
        };
        let mut arq = LivroArquivo::abrir(&caminho).expect("abre o livro de recibos");
        antes_de_enviar(&mut arq, &destino, b"a", cons.clone()).unwrap();
        antes_de_enviar(&mut arq, &destino, b"b", cons.clone()).unwrap();

        let livro = LivroGateway::em_memoria().await;
        let mut cursor = CursorRecibos::default();
        assert_eq!(
            livro
                .espelhar_recibos_saida_desde(&caminho, &mut cursor)
                .await
                .unwrap(),
            2
        );
        assert_eq!(cursor.ultimo_seq, Some(2));
        // Arquivo sem mudança: nada a fazer.
        assert_eq!(
            livro
                .espelhar_recibos_saida_desde(&caminho, &mut cursor)
                .await
                .unwrap(),
            0
        );

        antes_de_enviar(&mut arq, &destino, b"c", cons).unwrap();
        assert_eq!(
            livro
                .espelhar_recibos_saida_desde(&caminho, &mut cursor)
                .await
                .unwrap(),
            1
        );
        // Um cursor novo (gateway reiniciado) confere no livro e não duplica.
        let mut novo = CursorRecibos::default();
        assert_eq!(
            livro
                .espelhar_recibos_saida_desde(&caminho, &mut novo)
                .await
                .unwrap(),
            0
        );
        assert_eq!(novo.ultimo_seq, Some(3));
    }

    #[tokio::test]
    async fn test_espelhar_recibos_saida_sucesso() {
        let dir = tempfile::tempdir().unwrap();
        let caminho_recibos = dir.path().join(RECIBOS_SAIDA);

        let destino = Destino::de_url(TipoDestino::ProvedorIa, "https://api.exemplo.invalid/v1");
        let consentimento = Consentimento::Configuracao {
            chave: "teste".into(),
        };

        // Gravar 3 recibos
        let mut livro_arquivo = LivroArquivo::abrir(&caminho_recibos).unwrap();
        antes_de_enviar(
            &mut livro_arquivo,
            &destino,
            b"dados1",
            consentimento.clone(),
        )
        .unwrap();
        antes_de_enviar(
            &mut livro_arquivo,
            &destino,
            b"dados2",
            consentimento.clone(),
        )
        .unwrap();
        antes_de_enviar(
            &mut livro_arquivo,
            &destino,
            b"dados3",
            consentimento.clone(),
        )
        .unwrap();
        drop(livro_arquivo);

        let livro = LivroGateway::em_memoria().await;

        // Primeira espelhagem: 3 recibos
        let resultado = livro
            .espelhar_recibos_saida(&caminho_recibos)
            .await
            .unwrap();
        assert_eq!(resultado, 3);

        // Segunda espelhagem: 0 recibos (todos já espelhados)
        let resultado = livro
            .espelhar_recibos_saida(&caminho_recibos)
            .await
            .unwrap();
        assert_eq!(resultado, 0);

        // Gravar mais 1 recibo
        let mut livro_arquivo = LivroArquivo::abrir(&caminho_recibos).unwrap();
        antes_de_enviar(
            &mut livro_arquivo,
            &destino,
            b"dados4",
            consentimento.clone(),
        )
        .unwrap();
        drop(livro_arquivo);

        // Terceira espelhagem: 1 recibo
        let resultado = livro
            .espelhar_recibos_saida(&caminho_recibos)
            .await
            .unwrap();
        assert_eq!(resultado, 1);
    }

    #[tokio::test]
    async fn test_espelhar_recibos_saida_cadeia_quebrada() {
        let dir = tempfile::tempdir().unwrap();
        let caminho_recibos = dir.path().join(RECIBOS_SAIDA);

        let destino = Destino::de_url(TipoDestino::ProvedorIa, "https://api.exemplo.invalid/v1");
        let consentimento = Consentimento::Configuracao {
            chave: "teste".into(),
        };

        // Gravar 3 recibos
        let mut livro_arquivo = LivroArquivo::abrir(&caminho_recibos).unwrap();
        antes_de_enviar(
            &mut livro_arquivo,
            &destino,
            b"dados1",
            consentimento.clone(),
        )
        .unwrap();
        antes_de_enviar(
            &mut livro_arquivo,
            &destino,
            b"dados2",
            consentimento.clone(),
        )
        .unwrap();
        antes_de_enviar(
            &mut livro_arquivo,
            &destino,
            b"dados3",
            consentimento.clone(),
        )
        .unwrap();
        drop(livro_arquivo);

        // Adulterar o arquivo
        let mut conteudo = std::fs::read_to_string(&caminho_recibos).unwrap();
        conteudo = conteudo.replace("\"bytes\":", "\"bytes\":9999");
        std::fs::write(&caminho_recibos, conteudo).unwrap();

        let livro = LivroGateway::em_memoria().await;

        // Deve retornar erro
        let resultado = livro.espelhar_recibos_saida(&caminho_recibos).await;
        assert!(resultado.is_err());

        // Verificar que nada foi copiado
        let entradas = livro
            .ledger
            .list_by_tag("recibo_saida", 0, 500)
            .await
            .unwrap();
        assert_eq!(entradas.len(), 0);
    }
}
