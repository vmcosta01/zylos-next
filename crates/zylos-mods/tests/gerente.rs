use std::fs;
use std::path::Path;
use std::sync::Arc;

use tempfile::tempdir;
use zylos_assinatura::Chave;
use zylos_ganchos::{Entrada, Evento, ExecutorWasm, Tipo};
use zylos_mods::aprovacao::ARQUIVO_APROVACOES;
use zylos_mods::pacote::ler_pasta;
use zylos_mods::{validar_pasta, Aprovacoes, Gerente, GerenteCompartilhado, Opcoes, SemRede};

const WASM_BYTES: &[u8] = include_bytes!("mods/guarda.wasm");
const MOD_TOML: &str = include_str!("../exemplos/guarda/mod.toml");

fn preparar_casa(casa: &Path) {
    let pasta_mod = casa.join("mods").join("guarda");
    fs::create_dir_all(&pasta_mod).expect("falha ao criar pasta do mod");

    fs::write(pasta_mod.join("mod.toml"), MOD_TOML).expect("falha ao escrever mod.toml");
    fs::write(pasta_mod.join("mod.wasm"), WASM_BYTES).expect("falha ao escrever mod.wasm");

    let pasta_dados = casa.join("dados");
    fs::create_dir_all(&pasta_dados).expect("falha ao criar pasta de dados");
    fs::write(pasta_dados.join("oi.txt"), "ola mundo").expect("falha ao escrever oi.txt");

    let pacote = ler_pasta(&pasta_mod).expect("falha ao ler pacote");

    let chave = Chave::gerar();
    zylos_assinatura::assinar_pasta(&pasta_mod, "guarda", 1, &chave)
        .expect("falha ao assinar pasta");

    let publica = chave.publica_hex();
    fs::write(casa.join("mods-chaves.txt"), format!("{publica}\n"))
        .expect("falha ao gravar chaves");

    let mut aprovacoes = Aprovacoes::do_arquivo(&casa.join(ARQUIVO_APROVACOES));
    aprovacoes.aprovar(&pacote).expect("aprovar");
}

fn opcoes_padrao(casa: &Path) -> Opcoes {
    Opcoes {
        casa: casa.to_path_buf(),
        projeto: None,
        modo_seguro: false,
        http: Arc::new(SemRede),
    }
}

#[test]
fn carrega_um_mod_e_tres_ganchos() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    let (gerente, avisos) = Gerente::carregar(opcoes_padrao(dir.path()));
    assert!(avisos.is_empty(), "avisos inesperados: {avisos:?}");

    let lista = gerente.lista();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].nome, "guarda");

    let ganchos = gerente.ganchos();
    assert_eq!(ganchos.len(), 3);
    for g in &ganchos {
        assert_eq!(g.tipo, Tipo::Wasm);
        assert_eq!(g.modulo.as_deref(), Some("guarda"));
        assert!(g.fonte.starts_with("mod:guarda"));
        assert!(g.nome.starts_with("guarda: "));
        assert!(g.tempo_limite_s.unwrap_or(0) > 0);
        assert!(g.se_falhar.is_none());
    }
}

#[test]
fn sem_aprovacao_carrega_zero_mods() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    // Remove o arquivo de aprovações para simular ausência
    let caminho_aprovacoes = dir.path().join(ARQUIVO_APROVACOES);
    if caminho_aprovacoes.exists() {
        fs::remove_file(&caminho_aprovacoes).expect("falha ao remover aprovações");
    }

    let (gerente, avisos) = Gerente::carregar(opcoes_padrao(dir.path()));
    assert_eq!(gerente.lista().len(), 0);
    assert_eq!(avisos.len(), 1);
    assert!(avisos[0].contains("guarda"));
}

#[test]
fn modo_seguro_pelo_arquivo_carrega_zero_mods() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    fs::write(dir.path().join("mods-modo-seguro"), "")
        .expect("falha ao criar arquivo de modo seguro");

    let (gerente, avisos) = Gerente::carregar(opcoes_padrao(dir.path()));
    assert_eq!(gerente.lista().len(), 0);
    assert!(gerente.modo_seguro());
    assert!(avisos.iter().any(|a| a.contains("modo seguro")));
}

#[test]
fn evento_bloqueia_ferramenta() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    let (gerente, _) = Gerente::carregar(opcoes_padrao(dir.path()));

    let entrada = r#"{"evento":"antes_ferramenta","ferramenta":"arquivos.apagar"}"#;
    let resultado = gerente.evento("guarda", "gancho", entrada);

    assert!(resultado.is_ok(), "erro no evento: {:?}", resultado.err());
    let texto = resultado.expect("resultado ok");
    assert!(
        texto.contains("bloquear"),
        "esperado 'bloquear' na resposta, obtido: {texto}"
    );
}

#[test]
fn estado_persiste_entre_gerentes() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    let (gerente1, _) = Gerente::carregar(opcoes_padrao(dir.path()));

    let r1 = gerente1
        .evento("guarda", "teste", r#"{"acao":"estado"}"#)
        .expect("primeira chamada falhou");
    let r2 = gerente1
        .evento("guarda", "teste", r#"{"acao":"estado"}"#)
        .expect("segunda chamada falhou");

    // O contador deve ter avançado entre as chamadas
    assert_ne!(r1, r2);

    let caminho_estado = dir.path().join("mods-estado").join("guarda.json");
    assert!(caminho_estado.exists(), "arquivo de estado não foi criado");

    drop(gerente1);

    let (gerente2, _) = Gerente::carregar(opcoes_padrao(dir.path()));
    let r3 = gerente2
        .evento("guarda", "teste", r#"{"acao":"estado"}"#)
        .expect("terceira chamada falhou");

    // O novo gerente continua o contador de onde o anterior parou
    assert_ne!(r2, r3);
}

#[test]
fn recarregar_remove_mod_sem_reassinatura() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    let (gerente, _) = Gerente::carregar(opcoes_padrao(dir.path()));
    assert_eq!(gerente.lista().len(), 1);

    // Altera o wasm sem reassinar
    let caminho_wasm = dir.path().join("mods").join("guarda").join("mod.wasm");
    fs::write(&caminho_wasm, b"wasm alterado invalido").expect("falha ao sobrescrever wasm");

    let (avisos, mudancas) = gerente.recarregar();

    assert!(
        avisos.iter().any(|a| a.contains("guarda")),
        "esperado aviso sobre guarda, obtido: {avisos:?}"
    );
    assert!(
        mudancas
            .iter()
            .any(|(nome, acao)| nome == "guarda" && *acao == "removido"),
        "esperado remocao de guarda, obtido: {mudancas:?}"
    );
    assert_eq!(gerente.lista().len(), 0);
}

#[test]
fn validar_pasta_boa_retorna_ok() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    let pasta_mod = dir.path().join("mods").join("guarda");
    let relatorio = validar_pasta(&pasta_mod, dir.path());

    assert!(relatorio.ok());
    assert_eq!(relatorio.nome.as_deref(), Some("guarda"));
    assert!(relatorio.versao.is_some());
    assert!(relatorio.pacote.is_none());
    assert!(relatorio.assinatura.is_none());
    assert!(relatorio.codigo.is_none());
    assert_eq!(relatorio.aprovacao, "aprovado");
}

#[test]
fn validar_pasta_sem_assinatura_retorna_erro() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    let pasta_mod = dir.path().join("mods").join("guarda");

    // Remove os arquivos de assinatura
    for entrada in fs::read_dir(&pasta_mod).expect("falha ao ler pasta") {
        let entrada = entrada.expect("falha ao ler entrada");
        let nome = entrada.file_name();
        let nome_str = nome.to_string_lossy();
        if nome_str == zylos_assinatura::ARQUIVO {
            fs::remove_file(entrada.path()).ok();
        }
    }

    let relatorio = validar_pasta(&pasta_mod, dir.path());

    assert!(!relatorio.ok());
    assert!(
        relatorio.assinatura.is_some(),
        "esperado erro de assinatura, obtido: {:?}",
        relatorio.assinatura
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn executor_wasm_esconde_senha() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());

    let (gerente, _) = Gerente::carregar(opcoes_padrao(dir.path()));
    let compartilhado = GerenteCompartilhado(Arc::new(gerente));

    let gancho = zylos_ganchos::Gancho {
        nome: "guarda: enviar_mensagem".into(),
        evento: Evento::EnviarMensagem,
        ferramentas: vec![],
        tipo: Tipo::Wasm,
        comando: None,
        url: None,
        instrucao: None,
        bot: None,
        tempo_limite_s: Some(10),
        se_falhar: None,
        modulo: Some("guarda".into()),
        pausa: false,
        fonte: "mod:guarda".into(),
    };

    let entrada = Entrada {
        evento: Evento::EnviarMensagem,
        mensagem: Some("a senha".into()),
        ..Default::default()
    };

    let resultado = compartilhado.chamar(&gancho, &entrada).await;

    assert!(
        resultado.is_ok(),
        "erro no executor wasm: {:?}",
        resultado.err()
    );
    let texto = resultado.expect("resultado ok");
    assert!(
        texto.contains("[escondido]"),
        "esperado '[escondido]' na resposta, obtido: {texto}"
    );
    assert!(
        !texto.contains("\"a senha\""),
        "a senha original nao deveria aparecer na resposta: {texto}"
    );
}

/// F59.7: a execução fixa os mods no começo; recarregar no meio não muda o que ela usa.
#[tokio::test(flavor = "multi_thread")]
async fn mod_recarregado_no_meio_nao_muda_a_execucao() {
    let dir = tempdir().expect("falha ao criar tempdir");
    preparar_casa(dir.path());
    let gerente = Arc::new(Gerente::carregar(opcoes_padrao(dir.path())).0);
    let fixo = gerente.fixar();
    assert_eq!(fixo.ganchos().len(), 3);
    assert_eq!(fixo.versoes().get("guarda"), Some(&1));

    // Versão 2 no disco, assinada e aprovada: o recarregar troca o mod do gerente.
    let pasta_mod = dir.path().join("mods").join("guarda");
    fs::write(
        pasta_mod.join("mod.toml"),
        MOD_TOML.replace("versao = 1", "versao = 2"),
    )
    .expect("gravar mod.toml v2");
    let chave = Chave::gerar();
    zylos_assinatura::assinar_pasta(&pasta_mod, "guarda", 2, &chave).expect("assinar v2");
    fs::write(
        dir.path().join("mods-chaves.txt"),
        format!("{}\n", chave.publica_hex()),
    )
    .expect("gravar chaves");
    let pacote = ler_pasta(&pasta_mod).expect("ler v2");
    Aprovacoes::do_arquivo(&dir.path().join(ARQUIVO_APROVACOES))
        .aprovar(&pacote)
        .expect("aprovar v2");
    let (avisos, mudancas) = gerente.recarregar();
    assert!(
        mudancas.contains(&("guarda".to_string(), "recarregado")),
        "{mudancas:?} {avisos:?}"
    );
    assert!(
        avisos.iter().any(|a| a.contains("a nova vale da próxima")),
        "{avisos:?}"
    );
    assert_eq!(gerente.lista()[0].versao, 2);

    // A execução que já tinha começado continua com a versão 1.
    assert_eq!(fixo.versoes().get("guarda"), Some(&1));
    assert_eq!(gerente.fixar().versoes().get("guarda"), Some(&2));

    // E continua rodando o mod que fixou, mesmo depois de ele sumir do disco.
    fs::remove_dir_all(&pasta_mod).expect("apagar o mod");
    gerente.recarregar();
    assert!(gerente.lista().is_empty());
    let gancho = fixo
        .ganchos()
        .into_iter()
        .find(|g| g.evento == Evento::EnviarMensagem)
        .expect("gancho de mensagem");
    let entrada = Entrada {
        evento: Evento::EnviarMensagem,
        mensagem: Some("a senha".into()),
        ..Default::default()
    };
    let texto = fixo
        .chamar(&gancho, &entrada)
        .await
        .expect("mod fixado roda");
    assert!(texto.contains("[escondido]"), "{texto}");
    assert!(GerenteCompartilhado(gerente)
        .chamar(&gancho, &entrada)
        .await
        .is_err());
}

/// Rodada 6 (91): a v2 do mod num projeto não faz a v1 geral ser recusada nos outros lugares.
#[test]
fn versao_nova_num_projeto_nao_derruba_a_geral() {
    let dir = tempdir().unwrap();
    let casa = dir.path().join("casa");
    preparar_casa(&casa);
    let projeto = dir.path().join("projeto");
    let pasta = projeto.join(".zylos/mods/guarda");
    fs::create_dir_all(&pasta).unwrap();
    let publicar = |versao: u64| {
        let toml = MOD_TOML.replace("versao = 1", &format!("versao = {versao}"));
        fs::write(pasta.join("mod.toml"), toml).unwrap();
        fs::write(pasta.join("mod.wasm"), WASM_BYTES).unwrap();
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(&pasta, "guarda", versao, &chave).unwrap();
        let chaves = fs::read_to_string(casa.join("mods-chaves.txt")).unwrap();
        fs::write(
            casa.join("mods-chaves.txt"),
            format!("{chaves}{}\n", chave.publica_hex()),
        )
        .unwrap();
    };
    let no_projeto = || Opcoes {
        projeto: Some(projeto.clone()),
        ..opcoes_padrao(&casa)
    };
    publicar(2);
    assert_eq!(Gerente::carregar(no_projeto()).0.lista()[0].versao, 2);
    let (geral, avisos) = Gerente::carregar(opcoes_padrao(&casa));
    assert_eq!(geral.lista()[0].versao, 1, "{avisos:?}");
    // Na mesma pasta, voltar atrás continua recusado.
    publicar(1);
    let (g, avisos) = Gerente::carregar(no_projeto());
    assert!(g.lista().is_empty());
    assert!(avisos.iter().any(|a| a.contains("anterior")), "{avisos:?}");
}
