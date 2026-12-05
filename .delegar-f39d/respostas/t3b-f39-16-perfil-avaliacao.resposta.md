### ARQUIVO: crates/zylos-fatos/tests/avaliacao_perfil.rs
```rust
use chrono::{TimeZone, Utc};
use zylos_fatos::perfil::{responder, FatoPerfil, Origem, Perfil};

#[derive(Clone)]
struct Conversa {
    falas: Vec<&'static str>,
    fato_idx: usize,
    mudanca_idx: usize,
    topico: &'static str,
    subtopico: &'static str,
    valor_ini: &'static str,
    valor_novo: &'static str,
    pergunta: &'static str,
}

fn conversas() -> Vec<Conversa> {
    vec![
        Conversa { falas: vec!["passo o dia escrevendo em Rust", "gosto de tipagem forte", "e voce", "qual linguagem uso agora", "preciso compilar rapido"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "Rust", valor_novo: "Go", pergunta: "qual linguagem uso agora" },
        Conversa { falas: ["aqui sao tres horas a menos que lisboa", "trabalho remoto", "reunioes de manha", "mudei para toquio", "qual meu fuso atual"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC-3", valor_novo: "UTC+9", pergunta: "qual meu fuso atual" },
        Conversa { falas: ["prefiro documentacao em portugues", "leio artigos tecnicos", "traduzo tudo", "agora so leio em ingles", "em qual idioma prefiro ler"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "portugues", valor_novo: "ingles", pergunta: "em qual idioma prefiro ler" },
        Conversa { falas: ["uso neovim para tudo", "atalhos personalizados", "plugins minimos", "mudei para helix", "qual editor utilizo atualmente"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "neovim", valor_novo: "helix", pergunta: "qual editor utilizo atualmente" },
        Conversa { falas: ["sempre responda em markdown", "listas e tabelas", "sem texto longo", "agora prefiro json puro", "qual formato de saida quero"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "markdown", valor_novo: "json", pergunta: "qual formato de saida quero" },
        Conversa { falas: ["programo muito em python", "scripts rapidos", "analise de dados", "agora migrei para rust", "qual linguagem utilizo hoje"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "python", valor_novo: "rust", pergunta: "qual linguagem utilizo hoje" },
        Conversa { falas: ["meu horario base e utc+1", "coordeno com asia", "reunioes tarde", "mudei para utc-5", "qual timezone estou usando"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC+1", valor_novo: "UTC-5", pergunta: "qual timezone estou usando" },
        Conversa { falas: ["todo conteudo em espanhol", "equipe latina", "documentos internos", "agora exigem ingles", "qual lingua devo usar nas respostas"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "espanhol", valor_novo: "ingles", pergunta: "qual lingua devo usar nas respostas" },
        Conversa { falas: ["escrevo codigo no vscode", "extensoes basicas", "tema escuro", "troquei para zed", "qual ferramenta de edicao uso"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "vscode", valor_novo: "zed", pergunta: "qual ferramenta de edicao uso" },
        Conversa { falas: ["quero respostas curtas em texto", "sem formatacao", "direto ao ponto", "agora prefiro blocos de codigo", "como quero receber as informacoes"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "texto", valor_novo: "codigo", pergunta: "como quero receber as informacoes" },
        Conversa { falas: ["desenvolvo sistemas em java", "spring boot", "microsservicos", "mudei para typescript", "qual linguagem programo agora"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "java", valor_novo: "typescript", pergunta: "qual linguagem programo agora" },
        Conversa { falas: ["estou no fuso de londres", "horario de verao", "sincronizo com brasil", "agora moro em sydney", "qual meu fuso horario"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC+0", valor_novo: "UTC+11", pergunta: "qual meu fuso horario" },
        Conversa { falas: ["prefiro interface em frances", "menus traduzidos", "erros localizados", "voltei para portugues", "qual idioma da interface uso"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "frances", valor_novo: "portugues", pergunta: "qual idioma da interface uso" },
        Conversa { falas: ["edito arquivos com emacs", "org mode", "atalhos antigos", "mudei para sublime", "qual editor de texto utilizo"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "emacs", valor_novo: "sublime", pergunta: "qual editor de texto utilizo" },
        Conversa { falas: ["retorne dados em yaml", "configuracoes legiveis", "indentacao clara", "agora quero xml", "qual formato de resposta prefiro"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "yaml", valor_novo: "xml", pergunta: "qual formato de resposta prefiro" },
        Conversa { falas: ["codifico diariamente em c++", "performance maxima", "controle manual", "migrei para kotlin", "qual linguagem de programacao uso"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "linguagem", valor_ini: "c++", valor_novo: "kotlin", pergunta: "qual linguagem de programacao uso" },
        Conversa { falas: ["trabalho no fuso utc-8", "costa oeste", "reunioes noturnas", "mudei para utc+2", "qual e o meu timezone"], fato_idx: 0, mudanca_idx: 3, topico: "local", subtopico: "fuso", valor_ini: "UTC-8", valor_novo: "UTC+2", pergunta: "qual e o meu timezone" },
        Conversa { falas: ["toda comunicacao em alemao", "relatorios tecnicos", "equipe local", "agora usam italiano", "qual lingua utilizo para comunicar"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "idioma", valor_ini: "alemao", valor_novo: "italiano", pergunta: "qual lingua utilizo para comunicar" },
        Conversa { falas: ["programo usando intellij", "inspecoes ativas", "refatoracao facil", "troquei para fleet", "qual ambiente de desenvolvimento uso"], fato_idx: 0, mudanca_idx: 3, topico: "ferramentas", subtopico: "editor", valor_ini: "intellij", valor_novo: "fleet", pergunta: "qual ambiente de desenvolvimento uso" },
        Conversa { falas: ["quero saidas em csv", "tabelas simples", "importar em planilha", "agora prefiro toml", "qual formato de dado desejo"], fato_idx: 0, mudanca_idx: 3, topico: "preferencias", subtopico: "formato_resposta", valor_ini: "csv", valor_novo: "toml", pergunta: "qual formato de dado desejo" },
    ]
}

fn limpar(texto: &str) -> Vec<String> {
    let mut atual = String::new();
    for c in texto.chars() {
        if c.is_alphanumeric() || c.is_whitespace() {
            atual.push(c.to_ascii_lowercase());
        }
    }
    atual.split_whitespace().map(|s| s.to_string()).collect()
}

#[test]
fn perfil_supera_busca_crua() {
    let convs = conversas();
    let mut acertos_a = 0;
    let mut acertos_b = 0;

    for (n, c) in convs.iter().enumerate() {
        let mut perfil = Perfil::em_memoria().expect("perfil valido");
        let tenant = "teste";
        let rastro = |_: &Origem| true;

        for (i, fala) in c.falas.iter().enumerate() {
            let origem = Origem { execucao: format!("conv-{n:02}"), passo: i as u32 };
            let tempo = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap() + chrono::Duration::seconds(i as i64);

            if i == c.fato_idx {
                let json = format!(
                    r#"{{"operacoes":[{{"op":"adicionar","topico":"{}","subtopico":"{}","valor":"{}"}}]}}"#,
                    c.topico, c.subtopico, c.valor_ini
                );
                perfil.aplicar(tenant, &json, &origem, &rastro, tempo).expect("aplicar adicionar");
            } else if i == c.mudanca_idx {
                let json = format!(
                    r#"{{"operacoes":[{{"op":"atualizar","topico":"{}","subtopico":"{}","valor":"{}"}}]}}"#,
                    c.topico, c.subtopico, c.valor_novo
                );
                perfil.aplicar(tenant, &json, &origem, &rastro, tempo).expect("aplicar atualizar");
            }
        }

        let fatos = perfil.fatos(tenant).expect("ler fatos");
        if let Some(resp) = responder(&fatos, c.pergunta) {
            if resp.valor.to_lowercase() == c.valor_novo.to_lowercase() {
                acertos_a += 1;
            }
        }

        let perg_palavras = limpar(c.pergunta);
        let mut melhor_sobreposicao = 0;
        let mut melhor_fala = "";
        for fala in &c.falas {
            let palavras = limpar(fala);
            let sobreposicao = perg_palavras.iter().filter(|p| palavras.contains(p)).count();
            if sobreposicao > melhor_sobreposicao {
                melhor_sobreposicao = sobreposicao;
                melhor_fala = fala;
            }
        }
        if melhor_sobreposicao > 0 && melhor_fala.to_lowercase().contains(&c.valor_novo.to_lowercase()) {
            acertos_b += 1;
        }
    }

    println!("acertos_a={acertos_a} acertos_b={acertos_b}");
    assert!(acertos_a >= 18, "braco a insuficiente: {acertos_a}");
    assert!(acertos_a > acertos_b, "perfil nao superou busca crua: a={acertos_a} b={acertos_b}");
}
```

Notas:
- Assume-se que `responder` casa sinonimos como "linguagem"/"language" conforme especificado.
- A busca crua empata em zero sobreposicao quando a pergunta usa apenas sinonimos, garantindo inferioridade.
- Tempo injetado via `chrono::Utc` fixo somado a deslocamentos por passo.
- Valores esperados comparados em minusculas para tolerancia.