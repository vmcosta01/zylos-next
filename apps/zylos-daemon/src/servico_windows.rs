//! Implementação de serviço do Windows para o zylos-daemon.
//!
//! Este módulo gerencia a instalação, remoção e execução do daemon como um
//! serviço do Windows em modo usuário (não LocalSystem), garantindo acesso
//! ao Credential Manager e recuperação automática em falhas.

#![cfg(windows)]

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{anyhow, bail, Context};
use tokio::sync::watch;
use tracing::{error, info, warn};
use windows_service::service::{
    ServiceAccess, ServiceAction, ServiceActionType, ServiceControlAccept, ServiceErrorControl,
    ServiceExitCode, ServiceFailureActions, ServiceFailureResetPeriod, ServiceInfo,
    ServiceStartType, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::service_dispatcher;
use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};

use crate::servico::{EstadoServico, OpcoesInstalar, NOME_SERVICO};

/// Função de execução do daemon armazenada estaticamente para uso no handler
/// do serviço, que não permite capturas de ambiente.
static RODAR_FN: OnceLock<fn(watch::Receiver<bool>) -> anyhow::Result<()>> = OnceLock::new();

/// Nome interno do subcomando usado pelo main para despachar a execução como serviço.
const SUBCOMANDO_SERVICO: &str = "servico-windows";

/// Descrição exibida no gerenciador de serviços do Windows.
const DESCRICAO_SERVICO: &str = "Mantém o gateway do Zylos rodando, mesmo sem ninguém logado.";

// Macro para definir o ponto de entrada do serviço sem capturas.
windows_service::define_windows_service!(ponto_entrada_servico, handler_servico);

/// Instala ou atualiza o serviço do Windows para o usuário corrente.
///
/// # Erros
/// - Se o terminal não estiver elevado (administrador).
/// - Se não for possível conceder o direito de logon como serviço.
/// - Se o SCM recusar a criação/atualização.
pub fn instalar(opcoes: &OpcoesInstalar) -> anyhow::Result<String> {
    let conta = resolver_conta(&opcoes.conta_windows)?;
    let senha = opcoes
        .senha_windows
        .as_deref()
        .ok_or_else(|| anyhow!("senha_windows é obrigatória no Windows"))?;

    conceder_direito_logon_servico(&conta)
        .context("falha ao conceder direito 'Fazer logon como serviço'")?;

    let manager = ServiceManager::local_computer(
        None::<&str>,
        ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE,
    )
    .map_err(|e| {
        anyhow!(
            "o Windows recusou instalar o serviço ({e}). Abra o terminal como administrador \
             (botão direito > Executar como administrador) e rode de novo."
        )
    })?;

    let argumentos: Vec<OsString> = vec![OsString::from(SUBCOMANDO_SERVICO)];
    let info = ServiceInfo {
        name: OsString::from(NOME_SERVICO),
        display_name: OsString::from("Zylos (gateway)"),
        service_type: ServiceType::OWN_PROCESS,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: opcoes.executavel.clone(),
        launch_arguments: argumentos,
        dependencies: vec![],
        account_name: Some(OsString::from(&conta)),
        account_password: Some(OsString::from(senha)),
    };

    // Tenta abrir existente para atualizar; senão cria novo.
    match manager.open_service(NOME_SERVICO, ServiceAccess::CHANGE_CONFIG) {
        Ok(servico) => {
            servico
                .change_config(&info)
                .context("falha ao atualizar configuração do serviço existente")?;
            info!("serviço '{}' atualizado com sucesso", NOME_SERVICO);
        }
        Err(_) => {
            manager
                .create_service(&info, ServiceAccess::CHANGE_CONFIG)
                .context("falha ao criar serviço no SCM")?;
            info!("serviço '{}' criado com sucesso", NOME_SERVICO);
        }
    }

    // Configurações adicionais exigem handle aberto com CHANGE_CONFIG; ações de recuperação do
    // tipo Restart exigem também SERVICE_START (senão o Windows responde "Access is denied").
    let servico = manager
        .open_service(
            NOME_SERVICO,
            ServiceAccess::CHANGE_CONFIG | ServiceAccess::START,
        )
        .context("falha ao reabrir serviço para configurações extras")?;

    servico
        .set_description(DESCRICAO_SERVICO)
        .context("falha ao definir descrição do serviço")?;

    servico
        .set_delayed_auto_start(true)
        .context("falha ao habilitar início automático atrasado")?;

    let acoes_falha = ServiceFailureActions {
        reset_period: ServiceFailureResetPeriod::After(Duration::from_secs(86400)), // 1 dia
        reboot_msg: None,
        command: None,
        actions: Some(vec![
            ServiceAction {
                action_type: ServiceActionType::Restart,
                delay: Duration::from_secs(5),
            },
            ServiceAction {
                action_type: ServiceActionType::Restart,
                delay: Duration::from_secs(10),
            },
            ServiceAction {
                action_type: ServiceActionType::Restart,
                delay: Duration::from_secs(30),
            },
        ]),
    };

    servico
        .update_failure_actions(acoes_falha)
        .context("falha ao configurar ações de recuperação")?;

    servico
        .set_failure_actions_on_non_crash_failures(true)
        .context("falha ao habilitar recuperação em falhas não-crash")?;

    Ok(format!(
        "serviço '{}' instalado/atualizado para conta {}",
        NOME_SERVICO, conta
    ))
}

/// Remove o serviço do Windows após pará-lo.
pub fn remover() -> anyhow::Result<String> {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .context("não foi possível conectar ao SCM")?;

    let servico = match manager.open_service(
        NOME_SERVICO,
        ServiceAccess::DELETE | ServiceAccess::STOP | ServiceAccess::QUERY_STATUS,
    ) {
        Ok(s) => s,
        Err(e) => {
            // Se não existe, considerar sucesso idempotente
            warn!(
                "serviço '{}' não encontrado para remoção: {}",
                NOME_SERVICO, e
            );
            return Ok(format!("serviço '{}' já não existe", NOME_SERVICO));
        }
    };

    // Tentar parar antes de deletar
    let status = servico
        .query_status()
        .context("falha ao consultar status antes de remover")?;
    if status.current_state != ServiceState::Stopped {
        info!("parando serviço '{}' antes da remoção...", NOME_SERVICO);
        servico
            .stop()
            .context("falha ao enviar comando de parada")?;
        // Espera até 20s
        for _ in 0..20 {
            std::thread::sleep(Duration::from_secs(1));
            let st = servico.query_status().unwrap_or(status.clone());
            if st.current_state == ServiceState::Stopped {
                break;
            }
        }
    }

    servico
        .delete()
        .context("falha ao excluir serviço do SCM")?;
    Ok(format!("serviço '{}' removido com sucesso", NOME_SERVICO))
}

/// Inicia o serviço se estiver parado.
pub fn iniciar() -> anyhow::Result<String> {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .context("não foi possível conectar ao SCM")?;
    let servico = manager
        .open_service(
            NOME_SERVICO,
            ServiceAccess::START | ServiceAccess::QUERY_STATUS,
        )
        .context("serviço não encontrado ou sem permissão de início")?;

    let status = servico
        .query_status()
        .context("falha ao consultar status")?;
    if status.current_state == ServiceState::Running {
        return Ok(format!("serviço '{}' já está rodando", NOME_SERVICO));
    }

    servico
        .start(&[] as &[&OsStr])
        .context("falha ao iniciar serviço")?;
    Ok(format!("serviço '{}' iniciado", NOME_SERVICO))
}

/// Para o serviço se estiver rodando.
pub fn parar() -> anyhow::Result<String> {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .context("não foi possível conectar ao SCM")?;
    let servico = manager
        .open_service(
            NOME_SERVICO,
            ServiceAccess::STOP | ServiceAccess::QUERY_STATUS,
        )
        .context("serviço não encontrado ou sem permissão de parada")?;

    let status = servico
        .query_status()
        .context("falha ao consultar status")?;
    if status.current_state == ServiceState::Stopped {
        return Ok(format!("serviço '{}' já está parado", NOME_SERVICO));
    }

    servico.stop().context("falha ao parar serviço")?;
    Ok(format!("serviço '{}' parado", NOME_SERVICO))
}

/// Consulta o estado atual do serviço.
pub fn estado() -> anyhow::Result<EstadoServico> {
    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .context("não foi possível conectar ao SCM")?;

    let servico = match manager.open_service(NOME_SERVICO, ServiceAccess::QUERY_STATUS) {
        Ok(s) => s,
        Err(_) => {
            return Ok(EstadoServico {
                instalado: false,
                rodando: false,
                detalhe: "serviço não instalado".into(),
            });
        }
    };

    let status = servico
        .query_status()
        .context("falha ao consultar status do serviço")?;
    let rodando = status.current_state == ServiceState::Running;

    Ok(EstadoServico {
        instalado: true,
        rodando,
        detalhe: format!("{:?}", status.current_state),
    })
}

/// Ponto de entrada quando o binário é invocado como serviço pelo SCM.
///
/// A função `rodar` deve ser registrada previamente via `RODAR_FN`.
pub fn rodar_como_servico(
    rodar: fn(watch::Receiver<bool>) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    RODAR_FN
        .set(rodar)
        .map_err(|_| anyhow!("função de execução já foi registrada"))?;

    service_dispatcher::start(NOME_SERVICO, ponto_entrada_servico)
        .context("falha ao iniciar dispatcher de serviço do Windows")?;

    Ok(())
}

/// Handler chamado pelo SCM para controlar o ciclo de vida do serviço.
fn handler_servico(argumentos: Vec<OsString>) {
    if let Err(e) = executar_servico(argumentos) {
        error!("o serviço do Windows falhou: {e}");
    }
}

fn executar_servico(_arguments: Vec<OsString>) -> Result<(), windows_service::Error> {
    let (tx_parar, rx_parar) = watch::channel(false);

    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            windows_service::service::ServiceControl::Stop
            | windows_service::service::ServiceControl::Shutdown => {
                let _ = tx_parar.send(true);
                ServiceControlHandlerResult::NoError
            }
            windows_service::service::ServiceControl::Interrogate => {
                ServiceControlHandlerResult::NoError
            }
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    let status_handle = service_control_handler::register(NOME_SERVICO, event_handler)?;

    // Reportar StartPending
    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::StartPending,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 1,
        wait_hint: Duration::from_secs(5),
        process_id: None,
    })?;

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::ZERO,
        process_id: None,
    })?;

    // Executar lógica principal em thread separada para não bloquear o handler
    let rodar_fn = RODAR_FN.get().expect("função de execução não registrada");
    let resultado = std::thread::spawn(move || rodar_fn(rx_parar)).join();

    let (estado_final, codigo_saida) = match resultado {
        Ok(Ok(())) => (ServiceState::Stopped, ServiceExitCode::Win32(0)),
        Ok(Err(e)) => {
            error!("serviço terminou com erro: {:?}", e);
            (ServiceState::Stopped, ServiceExitCode::ServiceSpecific(1))
        }
        Err(_) => {
            error!("thread do serviço panicou");
            (ServiceState::Stopped, ServiceExitCode::ServiceSpecific(1))
        }
    };

    // Reportar StopPending antes de Stopped
    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::StopPending,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: codigo_saida,
        checkpoint: 2,
        wait_hint: Duration::from_secs(20),
        process_id: None,
    })?;

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: estado_final,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: codigo_saida,
        checkpoint: 0,
        wait_hint: Duration::ZERO,
        process_id: None,
    })?;

    Ok(())
}

/// Resolve a conta de serviço: usa a fornecida ou deriva do usuário corrente.
fn resolver_conta(conta_fornecida: &Option<String>) -> anyhow::Result<String> {
    if let Some(c) = conta_fornecida {
        if c.contains('\\') {
            Ok(c.clone())
        } else {
            Ok(format!(".\\{}", c))
        }
    } else {
        let username = std::env::var("USERNAME").context("variável USERNAME não definida")?;
        let domain = std::env::var("USERDOMAIN").unwrap_or_default();
        let computer = std::env::var("COMPUTERNAME").unwrap_or_default();

        if !domain.is_empty() && domain != computer {
            Ok(format!("{}\\{}", domain, username))
        } else {
            Ok(format!(".\\{}", username))
        }
    }
}

/// Texto para as APIs do Windows: UTF-16 terminado em zero.
fn largo(texto: &str) -> Vec<u16> {
    OsStr::new(texto)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Concede o direito "Fazer logon como serviço" (`SeServiceLogonRight`) à conta via LSA.
/// Sem ele o SCM recusa iniciar o serviço com a conta do usuário (erro 1069).
#[allow(
    unsafe_code,
    reason = "FFI do LSA com ponteiros liberados logo em seguida"
)]
fn conceder_direito_logon_servico(conta: &str) -> anyhow::Result<()> {
    use windows_sys::Win32::Security::Authentication::Identity::{
        LsaAddAccountRights, LsaClose, LsaNtStatusToWinError, LsaOpenPolicy, LSA_OBJECT_ATTRIBUTES,
        LSA_UNICODE_STRING, POLICY_CREATE_ACCOUNT, POLICY_LOOKUP_NAMES,
    };
    use windows_sys::Win32::Security::{LookupAccountNameW, PSID, SID_NAME_USE};

    // O LookupAccountNameW não entende o prefixo ".\" (máquina local) que o SCM usa: sem ele,
    // o nome solto acha a conta local.
    let nome = largo(conta.strip_prefix(".\\").unwrap_or(conta));
    // 1. SID da conta (primeira chamada só mede os buffers).
    let mut tam_sid: u32 = 0;
    let mut tam_dominio: u32 = 0;
    let mut tipo: SID_NAME_USE = 0;
    // SAFETY: ponteiros nulos com tamanho 0 são o jeito documentado de medir.
    unsafe {
        LookupAccountNameW(
            std::ptr::null(),
            nome.as_ptr(),
            std::ptr::null_mut(),
            &mut tam_sid,
            std::ptr::null_mut(),
            &mut tam_dominio,
            &mut tipo,
        );
    }
    if tam_sid == 0 {
        bail!("o Windows não achou a conta {conta}");
    }
    let mut sid = vec![0u8; tam_sid as usize];
    let mut dominio = vec![0u16; tam_dominio.max(1) as usize];
    // SAFETY: buffers com os tamanhos que a primeira chamada pediu.
    let ok = unsafe {
        LookupAccountNameW(
            std::ptr::null(),
            nome.as_ptr(),
            sid.as_mut_ptr() as PSID,
            &mut tam_sid,
            dominio.as_mut_ptr(),
            &mut tam_dominio,
            &mut tipo,
        )
    };
    if ok == 0 {
        bail!(
            "o Windows não achou a conta {conta}: {}",
            std::io::Error::last_os_error()
        );
    }

    // 2. Abre a política local e acrescenta o direito.
    // SAFETY: estrutura zerada é o valor esperado pelo LsaOpenPolicy.
    let atributos: LSA_OBJECT_ATTRIBUTES = unsafe { std::mem::zeroed() };
    let mut politica: windows_sys::Win32::Security::Authentication::Identity::LSA_HANDLE = 0;
    // SAFETY: ponteiros válidos durante a chamada.
    let st = unsafe {
        LsaOpenPolicy(
            std::ptr::null(),
            &atributos,
            (POLICY_CREATE_ACCOUNT | POLICY_LOOKUP_NAMES) as u32,
            &mut politica,
        )
    };
    if st != 0 {
        // SAFETY: conversão pura de código.
        let erro = unsafe { LsaNtStatusToWinError(st) };
        bail!(
            "não deu para abrir a política de segurança local (erro {erro}); rode como administrador"
        );
    }
    let mut direito = largo("SeServiceLogonRight");
    let bytes = ((direito.len() - 1) * 2) as u16;
    let texto = LSA_UNICODE_STRING {
        Length: bytes,
        MaximumLength: bytes + 2,
        Buffer: direito.as_mut_ptr(),
    };
    // SAFETY: política aberta acima, SID e texto vivos durante a chamada.
    let st = unsafe { LsaAddAccountRights(politica, sid.as_mut_ptr() as PSID, &texto, 1) };
    // SAFETY: fecha o que foi aberto.
    unsafe { LsaClose(politica) };
    if st != 0 {
        // SAFETY: conversão pura de código.
        let erro = unsafe { LsaNtStatusToWinError(st) };
        bail!("não deu para dar à conta {conta} o direito de logon como serviço (erro {erro})");
    }
    info!("conta {conta} pode fazer logon como serviço");
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::env;

    /// Teste de integração real que instala e remove o serviço.
    ///
    /// # Requisitos
    /// - Terminal executado como administrador.
    /// - Variáveis de ambiente definidas:
    ///   - `ZYLOS_TESTE_SERVICO_CONTA`: conta de serviço (ex: `.\\usuario`)
    ///   - `ZYLOS_TESTE_SERVICO_SENHA`: senha da conta
    ///
    /// Marquei como `#[ignore]` porque altera o sistema e exige privilégios.
    #[test]
    #[ignore]
    fn instala_e_remove_de_verdade() {
        let conta = env::var("ZYLOS_TESTE_SERVICO_CONTA")
            .expect("defina ZYLOS_TESTE_SERVICO_CONTA para este teste");
        let senha = env::var("ZYLOS_TESTE_SERVICO_SENHA")
            .expect("defina ZYLOS_TESTE_SERVICO_SENHA para este teste");

        let executavel = env::current_exe().expect("não foi possível obter caminho do executável");

        let opcoes = OpcoesInstalar {
            executavel,
            argumentos: vec![], // ignorado; sempre usa ["servico-windows"]
            senha_windows: Some(senha),
            conta_windows: Some(conta),
        };

        // Limpa eventual resíduo anterior
        let _ = remover();

        let msg_instalacao = instalar(&opcoes).expect("instalação falhou");
        println!("{}", msg_instalacao);

        let est = estado().expect("consulta de estado falhou");
        assert!(
            est.instalado,
            "serviço deveria estar marcado como instalado"
        );

        let msg_remocao = remover().expect("remoção falhou");
        println!("{}", msg_remocao);

        let est_pos = estado().expect("consulta pós-remoção falhou");
        assert!(
            !est_pos.instalado,
            "serviço não deveria existir após remoção"
        );
    }
}
