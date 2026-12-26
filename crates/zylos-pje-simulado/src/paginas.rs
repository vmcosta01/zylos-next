//! Páginas HTML do PJe simulado.
//! Usa o molde em pagina.html e escapa todo texto que vem de fora.
//! As funções devolvem a página inteira ou só o miolo da juntada.

use crate::cenario::Tela;
use crate::estado::{Estado, Protocolada};

fn pagina(titulo: &str, corpo: &str) -> String {
    include_str!("pagina.html")
        .replace("{{titulo}}", titulo)
        .replace("{{corpo}}", corpo)
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(crate) fn login(aviso: Option<&str>) -> String {
    let mut corpo = String::new();
    if let Some(a) = aviso {
        corpo.push_str(&format!("<div class=\"aviso\">{}</div>", esc(a)));
    }
    corpo.push_str(
       "<h1>Entrar</h1>\
       <form method=\"post\" action=\"/pje/login.seam\">\
       <label for=\"cpf\">CPF/CNPJ<input id=\"cpf\" name=\"cpf\"></label>\
       <label for=\"senha\">Senha<input id=\"senha\" name=\"senha\" type=\"password\"></label>\
       <label for=\"codigo\">Código do autenticador<input id=\"codigo\" name=\"codigo\"></label>\
       <label for=\"imagem\">Digite os caracteres da imagem<input id=\"imagem\" name=\"imagem\"></label>\
       <button type=\"submit\">Entrar</button></form>",
   );
    pagina("Entrar", &corpo)
}

pub(crate) fn painel(e: &Estado) -> String {
    let mut corpo = String::from("<h1>Painel</h1>");
    corpo.push_str("<nav><a href=\"/pje/painel.seam\">Expedientes</a> | <a href=\"/pje/painel.seam\">Acervo</a></nav>");
    corpo.push_str("<h2>Expedientes</h2>");
    if e.cenario.intimacao {
        corpo.push_str(
           "<p>Intimação pendente. <a href=\"/pje/processo.seam\" data-ciencia=\"1\">Tomar ciência</a> \
            <a href=\"/pje/peticaoPopup.seam\">Responder</a></p>",
       );
    }
    corpo.push_str("<h2>Acervo</h2>");
    corpo.push_str(&format!(
        "<p>Processo: {} <a href=\"/pje/processo.seam\">Abrir</a></p>",
        esc(crate::PROCESSO)
    ));
    pagina("Painel", &corpo)
}

pub(crate) fn processo(e: &Estado) -> String {
    let mut corpo = String::from("<h1>Processo</h1>");
    corpo.push_str(&format!("<p>Número: {}</p>", esc(crate::PROCESSO)));
    corpo.push_str("<p><a href=\"/pje/peticaoPopup.seam\">Juntar documentos</a></p>");
    if e.cenario.intimacao {
        corpo
            .push_str("<p><a href=\"/pje/processo.seam\" data-ciencia=\"1\">Tomar ciência</a></p>");
    }
    pagina("Processo", &corpo)
}

fn opcoes_tipos(e: &Estado, atual: &str) -> String {
    let mut s = String::from("<option value=\"\">Selecione</option>");
    for t in e.tipos() {
        let sel = if t == atual { " selected" } else { "" };
        s.push_str(&format!(
            "<option value=\"{}\"{}>{}</option>",
            esc(t),
            sel,
            esc(t)
        ));
    }
    s
}

fn marcado(sim: bool) -> &'static str {
    if sim {
        " checked"
    } else {
        ""
    }
}

fn anexos(e: &Estado) -> String {
    let mut s = String::from(
        "<h2>Anexos</h2><label for=\"uploadAnexos:file\">Adicionar<input type=\"file\" \
         id=\"uploadAnexos:file\" multiple data-url=\"/pje/anexo\"></label>",
    );
    for a in &e.minuta().anexos {
        let id = a.id;
        let certo = if a.tipo.is_empty() || a.descricao.is_empty() {
            ""
        } else {
            " ✓"
        };
        s.push_str(&format!(
            "<fieldset class=\"anexo\"><legend>{nome}{certo}</legend>\
             <label for=\"quadroAnexos:{id}:tipoDoc\">Tipo de documento\
             <select id=\"quadroAnexos:{id}:tipoDoc\" data-campo=\"anexo-{id}-tipo\">{tipos}</select></label>\
             <label for=\"quadroAnexos:{id}:descDoc\">Descrição\
             <input id=\"quadroAnexos:{id}:descDoc\" data-campo=\"anexo-{id}-descricao\" value=\"{descricao}\"></label>\
             <label><input type=\"checkbox\" id=\"quadroAnexos:{id}:sigiloso\" \
             data-campo=\"anexo-{id}-sigiloso\"{sigiloso}> Sigiloso</label>\
             <button type=\"button\" data-retirar=\"{id}\">Remover</button></fieldset>",
            nome = esc(&a.arquivo.nome),
            tipos = opcoes_tipos(e, &a.tipo),
            descricao = esc(&a.descricao),
            sigiloso = marcado(a.sigiloso),
        ));
    }
    s
}

pub(crate) fn juntada_miolo(e: &Estado, aviso: Option<&str>) -> String {
    let m = e.minuta();
    let mut s = String::new();
    if let Some(a) = aviso {
        s.push_str(&format!(
            "<div class=\"aviso\" role=\"alert\">{}</div>",
            esc(a)
        ));
    }
    let rotulo_tipo = if e.cenario.tela == Tela::RotuloTrocado {
        "Classe do documento"
    } else {
        "Tipo de documento"
    };
    s.push_str("<h1>Juntar documentos</h1>");
    s.push_str(&format!(
        "<p>Número do processo: {}</p>",
        esc(crate::PROCESSO)
    ));
    s.push_str(&format!(
       "<label for=\"cbTDDecoration:cbTD\">{}<select id=\"cbTDDecoration:cbTD\" name=\"cbTDDecoration:cbTD\" data-campo=\"tipo\">{}</select></label>",
       rotulo_tipo,
       opcoes_tipos(e, &m.tipo)
   ));
    s.push_str(&format!(
       "<label for=\"ipDescDecoration:ipDesc\">Descrição<input id=\"ipDescDecoration:ipDesc\" name=\"ipDescDecoration:ipDesc\" data-campo=\"descricao\" value=\"{}\"></label>",
       esc(&m.descricao)
   ));
    s.push_str(&format!(
       "<label for=\"ipNro\">Número (opcional)<input id=\"ipNro\" name=\"ipNro\" data-campo=\"numero\" value=\"{}\"></label>",
       esc(&m.numero)
   ));
    s.push_str(&format!(
       "<label><input type=\"checkbox\" id=\"docPrincipalSigiloso\" data-campo=\"sigiloso\"{}> Sigiloso</label>",
       marcado(m.sigiloso)
   ));
    if let Some(resp) = m.responder {
        s.push_str(&format!(
           "<label><input type=\"checkbox\" id=\"respostaExpediente\" data-campo=\"responder\"{}> Responder expediente</label>",
           marcado(resp)
       ));
    }
    s.push_str(
       "<fieldset><legend>Forma de envio</legend>\
       <label><input type=\"radio\" name=\"forma\" id=\"raTipoDocPrincipal:0\" value=\"pdf\" checked> Arquivo PDF</label>\
       <label><input type=\"radio\" name=\"forma\" id=\"raTipoDocPrincipal:1\" value=\"editor\" disabled> Editor de texto</label></fieldset>",
   );
    if let Some(pr) = &m.principal {
        s.push_str(&format!(
            "<p>Petição: {} <button type=\"button\" data-retirar=\"0\">Remover</button></p>",
            esc(&pr.nome)
        ));
    } else {
        s.push_str(
           "<label for=\"uploadDocumentoPrincipal:file\">Arquivo da petição<input type=\"file\" id=\"uploadDocumentoPrincipal:file\" data-url=\"/pje/principal\"></label>",
       );
    }
    if m.principal.is_some() {
        s.push_str(&anexos(e));
    }
    let falta = e.falta();
    let estado = match e.cenario.muda_depois_de_pronta_ms {
        _ if !falta.is_empty() => " disabled".to_string(),
        Some(ms) => format!(
            " data-muda=\"{ms}\" data-igual=\"{}\"",
            e.cenario.troca_igual
        ),
        None => String::new(),
    };
    s.push_str(&format!(
        "<p><button type=\"button\" id=\"btn-assinador\"{estado}>Assinar documento(s)</button></p>",
    ));
    if e.cenario.tela == Tela::BotaoDesconhecido {
        s.push_str("<p><button type=\"button\">Enviar para triagem</button></p>");
    }
    if !falta.is_empty() {
        s.push_str(&format!(
            "<p class=\"falta\">Falta: {}</p>",
            esc(&falta.join(", "))
        ));
    }
    s.push_str("<p id=\"situacao\" role=\"alert\"></p>");
    if e.cenario.tela == Tela::AvisoPorCima {
        s.push_str(
           "<div class=\"dialogo\" role=\"dialog\" aria-label=\"Pesquisa de satisfação\">\
            <div class=\"caixa\"><p>Pesquisa de satisfação</p><button type=\"button\" data-fechar=\"1\">Fechar</button></div></div>",
       );
    }
    s
}

pub(crate) fn juntada(e: &Estado) -> String {
    let miolo = juntada_miolo(e, None);
    pagina(
        "Juntar documentos",
        &format!("<div id=\"juntada\">{miolo}</div>"),
    )
}

pub(crate) fn comprovante(e: &Estado, p: &Protocolada) -> String {
    let mut corpo = String::from("<h1>Protocolo realizado</h1>");
    corpo.push_str(&format!("<p>ID do documento: {}</p>", p.id_documento));
    if e.cenario.recibo != crate::cenario::TipoRecibo::Nenhum {
        corpo.push_str(&format!(
            "<p><a href=\"/pje/recibo.pdf?id={}\">Baixar comprovante</a></p>",
            p.id_documento
        ));
    }
    pagina("Protocolo realizado", &corpo)
}

pub(crate) fn autos(e: &Estado) -> String {
    let mut corpo = String::from("<h1>Autos</h1>");
    for p in e.protocoladas() {
        corpo.push_str(&format!(
            "<p>ID {}, {}, juntada em {}: {}</p>",
            p.id_documento,
            esc(&p.minuta.tipo),
            p.quando.format("%d/%m/%Y às %H:%M:%S"),
            esc(&p.minuta.descricao)
        ));
    }
    pagina("Autos", &corpo)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::cenario::{Cenario, Tela, TipoRecibo};

    fn estado(c: Cenario) -> Estado {
        Estado::novo(c)
    }

    #[test]
    fn escapa_nome_com_aspas_e_menor() {
        let mut e = estado(Cenario::default());
        e.entrar();
        e.por_principal("a\"<b>.pdf", b"%PDF-1.4").unwrap();
        let html = juntada_miolo(&e, None);
        assert!(html.contains("a&quot;&lt;b&gt;.pdf"));
        assert!(!html.contains("a\"<b>.pdf"));
    }

    #[test]
    fn botao_desligado_e_ligado() {
        let mut e = estado(Cenario::default());
        assert!(juntada_miolo(&e, None).contains("id=\"btn-assinador\" disabled"));
        e.entrar();
        e.gravar_campo("tipo", "Petição (outras)").unwrap();
        e.por_principal("p.pdf", b"%PDF-1.4").unwrap();
        let html = juntada_miolo(&e, None);
        assert!(!html.contains("id=\"btn-assinador\" disabled"));
        assert!(html.contains("id=\"btn-assinador\""));
    }

    #[test]
    fn telas_trocam_rotulo_botao_e_aviso() {
        let e = estado(Cenario {
            tela: Tela::RotuloTrocado,
            ..Default::default()
        });
        assert!(juntada_miolo(&e, None).contains("Classe do documento"));
        let e = estado(Cenario {
            tela: Tela::BotaoDesconhecido,
            ..Default::default()
        });
        assert!(juntada_miolo(&e, None).contains("Enviar para triagem"));
        let e = estado(Cenario {
            tela: Tela::AvisoPorCima,
            ..Default::default()
        });
        let html = juntada_miolo(&e, None);
        assert!(html.contains("role=\"dialog\""));
        assert!(html.contains("Pesquisa de satisfação"));
    }

    #[test]
    fn intimacao_mostra_responder() {
        let mut e = estado(Cenario {
            intimacao: true,
            ..Default::default()
        });
        e.entrar();
        e.abrir_juntada().unwrap();
        assert!(juntada_miolo(&e, None).contains("Responder expediente"));
        assert!(juntada_miolo(&e, None).contains("id=\"respostaExpediente\""));
    }

    #[test]
    fn recibo_sem_link_quando_nenhum() {
        let e = estado(Cenario {
            recibo: TipoRecibo::Nenhum,
            ..Default::default()
        });
        let p = crate::estado::Protocolada {
            id_documento: 70010001,
            quando: chrono::NaiveDateTime::default(),
            minuta: Default::default(),
        };
        assert!(!comprovante(&e, &p).contains("Baixar comprovante"));
    }
}
