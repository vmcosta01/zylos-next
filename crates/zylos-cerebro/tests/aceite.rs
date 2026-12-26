//! Aceite do 89.2: ligações, renomear, clientes separados, versão esperada e edição por fora.

use std::path::Path;

use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Cerebro, Nova, Pagina};
use zylos_cerebro::Erro;

fn criar(c: &Cerebro, cliente: Option<&str>, tipo: Tipo, titulo: &str, corpo: &str) -> Pagina {
    c.criar(&Nova {
        autor: Autor::Zylos,
        tipo,
        cliente,
        caderno: "",
        titulo,
        corpo,
    })
    .unwrap()
}

fn ids(paginas: &[Pagina]) -> Vec<&str> {
    let mut ids: Vec<&str> = paginas.iter().map(|p| p.id.as_str()).collect();
    ids.sort_unstable();
    ids
}

fn arquivos(pasta: &Path) -> Vec<String> {
    let mut nomes: Vec<String> = std::fs::read_dir(pasta)
        .unwrap()
        .map(|i| i.unwrap().file_name().into_string().unwrap())
        .collect();
    nomes.sort();
    nomes
}

#[test]
fn renomear_nao_quebra_ligacao_nenhuma() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let ana = criar(&c, None, Tipo::Pessoa, "Ana", "Eu sou [[Ana]].\n");
    let obra = criar(
        &c,
        None,
        Tipo::Assunto,
        "Obra",
        "[[ana#Contato|ela]] e `[[Ana]]`\n",
    );
    // Uma página de cliente também aponta para a geral.
    let caso = criar(&c, Some("alfa"), Tipo::Processo, "Caso", "Ver [[Ana]].\n");
    let nota = criar(&c, None, Tipo::Nota, "Nota", "Ligar para [[Ana]].\n");

    let nova = c.renomear(&ana.id, "Ana Souza", 1, Autor::Pessoa).unwrap();
    assert_eq!(nova.arquivo, "geral/Ana Souza.md");
    assert_eq!(nova.apelidos, ["Ana"]);
    assert_eq!(nova.corpo, "Eu sou [[Ana Souza]].\n");
    assert_eq!(
        c.ler(&obra.id).unwrap().corpo,
        "[[Ana Souza#Contato|ela]] e `[[Ana]]`\n"
    );
    assert_eq!(c.ler(&caso.id).unwrap().corpo, "Ver [[Ana Souza]].\n");
    let relida = c.ler(&nota.id).unwrap();
    assert_eq!(
        (relida.corpo.as_str(), relida.versao),
        ("Ligar para [[Ana]].\n", 1)
    );

    assert_eq!(ids(&c.resolver("ANA", None).unwrap()), [&ana.id]);
    let mut esperadas = [obra.id.as_str(), &nota.id];
    esperadas.sort_unstable();
    assert_eq!(ids(&c.apontam_para(&ana.id, None).unwrap()), esperadas);
    assert_eq!(c.apontam_para(&ana.id, Some("alfa")).unwrap().len(), 3);
    assert_eq!(
        arquivos(&pasta.path().join("geral")),
        ["Ana Souza.md", "Nota.md", "Obra.md"]
    );

    // Só a maiúscula muda: é o mesmo arquivo, não um "(2)".
    let nova = c
        .renomear(&ana.id, "ANA Souza", nova.versao, Autor::Pessoa)
        .unwrap();
    assert_eq!(nova.arquivo, "geral/ANA Souza.md");
}

#[test]
fn nome_novo_que_ja_existia_nao_deixa_a_ligacao_antiga_ambigua() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let ana = criar(&c, None, Tipo::Pessoa, "Ana", "");
    let bia = criar(&c, None, Tipo::Pessoa, "Bia", "");
    let obra = criar(&c, None, Tipo::Assunto, "Obra", "[[Ana]] e [[Bia]]");
    let bia = c.renomear(&bia.id, "Ana", 1, Autor::Pessoa).unwrap();
    assert_eq!(bia.arquivo, "geral/Ana (2).md");
    assert_eq!(
        c.ler(&obra.id).unwrap().corpo,
        "[[geral/Ana]] e [[Ana (2)]]"
    );
    assert_eq!(ids(&c.apontam_para(&ana.id, None).unwrap()), [&obra.id]);
    assert_eq!(ids(&c.apontam_para(&bia.id, None).unwrap()), [&obra.id]);
    // O nome do arquivo antigo também continua valendo.
    c.renomear(&bia.id, "Carla", bia.versao, Autor::Pessoa)
        .unwrap();
    assert_eq!(ids(&c.resolver("Ana (2)", None).unwrap()), [&bia.id]);
}

#[test]
fn clientes_homonimos_ficam_separados() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let a = criar(&c, Some("alfa"), Tipo::Cliente, "João Silva", "");
    let b = criar(
        &c,
        Some("beta"),
        Tipo::Cliente,
        "João Silva",
        "[[João Silva]]",
    );
    assert_eq!(
        ids(&c.resolver("joao silva", Some("alfa")).unwrap()),
        [&a.id]
    );
    assert_eq!(ids(&c.listar(Some("beta")).unwrap()), [&b.id]);
    assert!(c.resolver("João Silva", None).unwrap().is_empty());
    assert!(c
        .resolver("alfa/João Silva", Some("beta"))
        .unwrap()
        .is_empty());
    assert!(c.apontam_para(&a.id, Some("alfa")).unwrap().is_empty());
    assert!(c.ligacao_para(&a.id, Some("beta")).is_err());
    assert!(c.ligacao_para(&a.id, None).is_err());
    assert_eq!(
        c.ligacao_para(&a.id, Some("alfa")).unwrap(),
        "[[João Silva]]"
    );
}

#[test]
fn ligacao_ambigua_devolve_todas_e_a_escrita_diz_qual() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let um = criar(&c, Some("alfa"), Tipo::Pessoa, "Ana", "");
    let dois = criar(&c, None, Tipo::Pessoa, "Ana", "");
    assert_eq!(c.resolver("Ana", Some("alfa")).unwrap().len(), 2);
    assert_eq!(
        c.ligacao_para(&um.id, Some("alfa")).unwrap(),
        "[[alfa/Ana|Ana]]"
    );
    assert_eq!(
        ids(&c.resolver("alfa/ana.md", Some("alfa")).unwrap()),
        [&um.id]
    );
    assert_eq!(c.ligacao_para(&dois.id, None).unwrap(), "[[Ana]]");
}

#[test]
fn versao_antiga_e_recusada_e_nada_e_escrito() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let p = criar(&c, None, Tipo::Assunto, "Obra", "um");
    c.gravar(&p.id, "dois", 1, Autor::Zylos).unwrap();
    for erro in [
        c.gravar(&p.id, "três", 1, Autor::Pessoa).unwrap_err(),
        c.renomear(&p.id, "Outra", 1, Autor::Pessoa).unwrap_err(),
        c.voltar(&p.id, 1, 1).unwrap_err(),
    ] {
        assert!(matches!(
            erro,
            Erro::Mudou {
                esperada: 1,
                atual: 2
            }
        ));
    }
    assert_eq!(c.ler(&p.id).unwrap().corpo, "dois");

    assert_eq!(c.voltar(&p.id, 1, 2).unwrap().corpo, "um");
    let autores: Vec<Autor> = c.versoes(&p.id).unwrap().iter().map(|v| v.autor).collect();
    assert_eq!(autores, [Autor::Zylos, Autor::Zylos, Autor::Pessoa]);
    assert!(matches!(c.voltar(&p.id, 9, 3), Err(Erro::NaoExiste(_))));
}

#[test]
fn edicao_no_obsidian_vira_versao_e_o_cabecalho_dela_fica() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let p = criar(&c, None, Tipo::Assunto, "Obra", "um\n");
    let arquivo = pasta.path().join(&p.arquivo);
    let topo = format!(
        "---\nid: {} # meu comentário\ntipo: assunto\ntags: [x]\n---\n",
        p.id
    );
    std::fs::write(&arquivo, format!("{topo}dela\n")).unwrap();
    assert!(matches!(
        c.gravar(&p.id, "meu\n", 1, Autor::Zylos),
        Err(Erro::Mudou {
            esperada: 1,
            atual: 2
        })
    ));
    let lida = c.ler(&p.id).unwrap();
    assert_eq!((lida.corpo.as_str(), lida.versao), ("dela\n", 2));
    c.gravar(&p.id, "meu\n", 2, Autor::Zylos).unwrap();
    assert_eq!(
        std::fs::read_to_string(&arquivo).unwrap(),
        format!("{topo}meu\n")
    );
}

#[test]
fn nota_solta_da_pessoa_nao_ganha_cabecalho() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    std::fs::create_dir_all(pasta.path().join("alfa/reuniões")).unwrap();
    let antigo = pasta.path().join("alfa/reuniões/Segunda.md");
    std::fs::write(&antigo, "Falei com [[Ana]].\n").unwrap();
    let nota = c.listar(Some("alfa")).unwrap().remove(0);
    assert_eq!((nota.titulo.as_str(), nota.tipo), ("Segunda", Tipo::Nota));
    assert!(c.listar(None).unwrap().is_empty());

    // Renomeada por fora, continua a mesma.
    let novo = pasta.path().join("alfa/Terça.md");
    std::fs::rename(antigo, &novo).unwrap();
    let movida = c.ler(&nota.id).unwrap();
    assert_eq!((movida.titulo.as_str(), movida.versao), ("Terça", 1));

    assert!(c.gravar(&nota.id, "zylos", 1, Autor::Zylos).is_err());
    c.gravar(&nota.id, "eu\n", 1, Autor::Pessoa).unwrap();
    assert_eq!(std::fs::read_to_string(&novo).unwrap(), "eu\n");
}

#[test]
fn copia_feita_por_fora_e_outra_pagina() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let p = criar(&c, None, Tipo::Assunto, "Obra", "um\n");
    // Vem antes na ordem dos nomes, e mesmo assim não toma o lugar da original.
    std::fs::copy(
        pasta.path().join(&p.arquivo),
        pasta.path().join("geral/A.md"),
    )
    .unwrap();
    assert_eq!(c.listar(None).unwrap().len(), 2);
    assert_eq!(c.ler(&p.id).unwrap().arquivo, "geral/Obra.md");
    let copia = c
        .listar(None)
        .unwrap()
        .into_iter()
        .find(|x| x.id != p.id)
        .unwrap();
    assert_eq!(c.ler(&copia.id).unwrap().arquivo, "geral/A.md");
}

#[test]
fn queda_no_meio_nao_perde_nada() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let p = criar(&c, None, Tipo::Assunto, "Obra", "um\n");
    drop(c);
    // Arquivo trocado e movido, banco sem o commit, e um temporário esquecido.
    let texto = std::fs::read_to_string(pasta.path().join(&p.arquivo)).unwrap();
    std::fs::remove_file(pasta.path().join(&p.arquivo)).unwrap();
    std::fs::write(
        pasta.path().join("geral/Casa.md"),
        texto.replace("um", "dois"),
    )
    .unwrap();
    std::fs::write(pasta.path().join("geral/.x.tmp"), "metade").unwrap();

    let c = Cerebro::abrir(pasta.path()).unwrap();
    let lida = c.ler(&p.id).unwrap();
    assert_eq!((lida.corpo.as_str(), lida.versao), ("dois\n", 2));
    assert_eq!(c.versoes(&p.id).unwrap().len(), 2);
    assert_eq!(c.listar(None).unwrap().len(), 1);
}

#[test]
fn dois_programas_ao_mesmo_tempo_nao_se_atropelam() {
    let pasta = tempfile::tempdir().unwrap();
    let p = criar(
        &Cerebro::abrir(pasta.path()).unwrap(),
        None,
        Tipo::Assunto,
        "Obra",
        "",
    );
    let gravadas: usize = std::thread::scope(|s| {
        let filas: Vec<_> = (0..4)
            .map(|n| {
                let (pasta, id) = (pasta.path(), &p.id);
                s.spawn(move || {
                    let c = Cerebro::abrir(pasta).unwrap();
                    (0..10)
                        .filter(|i| {
                            let v = c.ler(id).unwrap().versao;
                            match c.gravar(id, &format!("{n}-{i}"), v, Autor::Zylos) {
                                Ok(_) => true,
                                Err(Erro::Mudou { .. }) => false,
                                Err(e) => panic!("{e}"),
                            }
                        })
                        .count()
                })
            })
            .collect();
        filas.into_iter().map(|f| f.join().unwrap()).sum()
    });
    let c = Cerebro::abrir(pasta.path()).unwrap();
    assert_eq!(c.ler(&p.id).unwrap().versao, 1 + gravadas as i64);
    assert!(gravadas > 0);
}

#[test]
fn etiquetas_fixar_e_caderno() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let p = criar(&c, Some("alfa"), Tipo::Nota, "Ideia", "x\n");
    let obra = criar(&c, Some("alfa"), Tipo::Assunto, "Obra", "[[alfa/Ideia]]");
    let etiquetas = ["#Prazo", "a ligar", "prazo", " "].map(String::from);
    let p = c.marcar(&p.id, &etiquetas, true, 1).unwrap();
    assert_eq!((p.fixada, p.versao, p.corpo.as_str()), (true, 2, "x\n"));
    assert_eq!(p.etiquetas, ["Prazo", "a-ligar"]);

    let p = c.mover(&p.id, "Reuniões", 2).unwrap();
    assert_eq!(p.arquivo, "alfa/Reuniões/Ideia.md");
    assert_eq!((p.cliente.as_deref(), p.fixada), (Some("alfa"), true));
    // A ligação pelo caminho antigo foi acertada.
    assert_eq!(
        ids(&c.apontam_para(&p.id, Some("alfa")).unwrap()),
        [&obra.id]
    );
    assert!(c.mover(&p.id, "..", 3).is_err());
    assert_eq!(c.mover(&p.id, "", 3).unwrap().arquivo, "alfa/Ideia.md");
}

#[test]
fn apagar_e_desfazer() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    std::fs::create_dir_all(pasta.path().join("geral")).unwrap();
    // Uma com `id` que sairia da pasta, outra sem cabeçalho nenhum.
    std::fs::write(
        pasta.path().join("geral/A.md"),
        "---\nid: ../../fora\n---\num",
    )
    .unwrap();
    std::fs::write(pasta.path().join("geral/B.md"), "dois").unwrap();
    for pagina in c.listar(None).unwrap() {
        assert!(matches!(c.apagar(&pagina.id, 9), Err(Erro::Mudou { .. })));
        c.apagar(&pagina.id, 1).unwrap();
        assert!(matches!(c.ler(&pagina.id), Err(Erro::NaoExiste(_))));
        assert_eq!(c.restaurar(&pagina.id).unwrap(), pagina);
        assert!(c.restaurar(&pagina.id).is_err());
    }
    assert_eq!(arquivos(&pasta.path().join("geral")), ["A.md", "B.md"]);
}

#[test]
fn anexos_ficam_com_o_cliente() {
    let pasta = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(pasta.path()).unwrap();
    let foto = c.anexar(Some("alfa"), "Foto: 1.PNG", b"png").unwrap();
    assert_eq!(foto, "alfa/anexos/Foto 1.png");
    let outra = c.anexar(Some("alfa"), "Foto 1.png", b"2").unwrap();
    assert_eq!(outra, "alfa/anexos/Foto 1 (2).png");
    let geral = c.anexar(None, "lista.md", b"-").unwrap();
    assert_eq!(geral, "geral/anexos/lista.txt");
    assert!(c.listar(Some("alfa")).unwrap().is_empty());
    assert_eq!(c.ler_anexo(Some("alfa"), &foto).unwrap(), b"png");
    assert_eq!(c.ler_anexo(Some("alfa"), &geral).unwrap(), b"-");
    std::fs::write(pasta.path().join("alfa/nota.md"), "x").unwrap();
    for (cliente, caminho) in [
        (None, foto.as_str()),
        (Some("beta"), &foto),
        (Some("alfa"), "alfa/nota.md"),
        (Some("alfa"), "alfa/anexos/../nota.md"),
        (Some("alfa"), "alfa/anexos/..\\nota.md"),
        (None, ".zylos/cerebro.db"),
        (None, "geral/anexos/"),
    ] {
        assert!(c.ler_anexo(cliente, caminho).is_err(), "{caminho}");
    }
}

#[test]
fn nota_importada_entra_uma_vez_so() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let nota = Nova {
        autor: Autor::Pessoa,
        tipo: Tipo::Nota,
        cliente: None,
        caderno: "Casa",
        titulo: "Obra",
        corpo: "tijolo\n",
    };
    assert!(c.importar("velha-1", &nota).unwrap());
    let p = c.ler("velha-1").unwrap();
    assert_eq!(
        (p.arquivo.as_str(), p.corpo.as_str()),
        ("geral/Casa/Obra.md", "tijolo\n")
    );
    assert!(!c.importar("velha-1", &nota).unwrap());
    c.apagar("velha-1", 1).unwrap();
    assert!(
        !c.importar("velha-1", &nota).unwrap(),
        "a apagada não volta"
    );
    assert!(c.listar(None).unwrap().is_empty());
}

#[test]
fn citadas_e_clientes() {
    let d = tempfile::tempdir().unwrap();
    let c = Cerebro::abrir(d.path()).unwrap();
    let nota = |cliente, titulo, corpo| {
        let nova = Nova {
            autor: Autor::Pessoa,
            tipo: Tipo::Nota,
            cliente,
            caderno: "",
            titulo,
            corpo,
        };
        c.criar(&nova).unwrap()
    };
    let ana = nota(None, "Ana", "");
    let obra = nota(Some("beta"), "Obra", "");
    let texto = "[[Obra]] e [[Ana|ela]], [[obra]], [[Sumida]] e [[Ata]]";
    let ata = nota(Some("beta"), "Ata", texto);
    let geral = nota(None, "Geral", "[[Obra]] é de outro cliente");
    let ids = |id: &str| -> Vec<String> {
        c.citadas_por(id)
            .unwrap()
            .into_iter()
            .map(|p| p.id)
            .collect()
    };
    assert_eq!(ids(&ata.id), [obra.id, ana.id]);
    assert!(ids(&geral.id).is_empty());
    assert_eq!(c.clientes().unwrap(), ["beta"]);
}
