//! Resultado por aba, relatório e inventário (F23.1).

use serde_json::{json, Value};

/// Uma requisição da página ao gateway.
#[derive(Debug, Clone)]
pub struct Requisicao {
    pub metodo: String,
    pub caminho: String,
    pub status: Option<u16>,
    pub falha: Option<String>,
}

impl Requisicao {
    /// 4xx, 5xx ou erro de rede.
    pub fn ruim(&self) -> bool {
        self.falha.is_some() || self.status.is_some_and(|s| s >= 400)
    }

    fn resumo(&self) -> String {
        let st = match (&self.falha, self.status) {
            (Some(f), _) => f.clone(),
            (None, Some(s)) => s.to_string(),
            // Sem resposta ainda: o SSE (`/events`) fica aberto.
            (None, None) => "aberta".into(),
        };
        format!("{} {} → {st}", self.metodo, self.caminho)
    }

    /// Caminho sem a query, para o inventário.
    fn rota(&self) -> String {
        let c = self.caminho.split('?').next().unwrap_or("");
        format!("{} {c}", self.metodo)
    }
}

pub struct Aba {
    pub classe: &'static str,
    pub chave: &'static str,
    pub erros_console: Vec<String>,
    pub requisicoes: Vec<Requisicao>,
    pub erros_teste: Vec<String>,
    pub tempo_ms: u64,
    pub texto: String,
}

impl Aba {
    /// Real, sem rota (possível casca) ou erro, para o inventário (F23.1).
    pub fn situacao(&self) -> &'static str {
        let rotas: Vec<&Requisicao> = self
            .requisicoes
            .iter()
            .filter(|r| !r.caminho.starts_with("/api/v1/events"))
            .collect();
        if !self.ok() || rotas.iter().any(|r| r.ruim()) {
            "erro"
        } else if rotas.is_empty() {
            "sem rota"
        } else {
            "real"
        }
    }

    pub fn ruins(&self) -> Vec<&Requisicao> {
        self.requisicoes.iter().filter(|r| r.ruim()).collect()
    }

    pub fn ok(&self) -> bool {
        self.erros_console.is_empty() && self.ruins().is_empty() && self.erros_teste.is_empty()
    }
}

fn rotulo(chave: &'static str) -> String {
    let i = zylos_cockpit::i18n::I18n::new(zylos_cockpit::i18n::Locale::PtBr);
    i.t(chave)
}

pub fn markdown(abas: &[Aba]) -> String {
    let mut s = String::from("# Teste de navegador do cockpit\n\n| Aba | Resultado | Tempo | Requisições | Problemas |\n|---|---|---|---|---|\n");
    for a in abas {
        let mut problemas: Vec<String> = a.erros_teste.clone();
        problemas.extend(a.ruins().iter().map(|r| r.resumo()));
        problemas.extend(a.erros_console.iter().map(|e| format!("console: {e}")));
        s.push_str(&format!(
            "| {} (`{}`) | {} | {} ms | {} | {} |\n",
            rotulo(a.chave),
            a.classe,
            if a.ok() { "ok" } else { "**erro**" },
            a.tempo_ms,
            a.requisicoes.len(),
            problemas.join("<br>").replace('|', "\\|"),
        ));
    }
    let ok = abas.iter().filter(|a| a.ok()).count();
    s.push_str(&format!("\n**{ok} de {} abas sem erro.**\n", abas.len()));
    s
}

pub fn json(abas: &[Aba]) -> Value {
    json!(abas
        .iter()
        .map(|a| json!({
            "aba": a.classe,
            "ok": a.ok(),
            "tempo_ms": a.tempo_ms,
            "erros_console": a.erros_console,
            "erros_teste": a.erros_teste,
            "requisicoes": a.requisicoes.iter().map(|r| json!({
                "metodo": r.metodo, "caminho": r.caminho, "status": r.status, "falha": r.falha,
            })).collect::<Vec<_>>(),
            "texto": a.texto,
        }))
        .collect::<Vec<_>>())
}

/// O inventário das abas (F23.1), gerado a partir do que a página chamou de verdade.
pub fn inventario(abas: &[Aba]) -> String {
    let mut s = String::from(
        "# Inventário das abas do cockpit\n\n\
         > Gerado por `cargo run -p zylos-cockpit-navegador -- --inventario docs/cockpit-abas.md`\n\
         > (F23.1). Não edite à mão: rode de novo depois de mudar uma aba.\n\n\
         Para cada aba: as rotas do gateway que ela chamou ao abrir (gateway real, pasta de dados\n\
         vazia, modo local), o resultado do teste de navegador (sem erro no console e sem\n\
         requisição 4xx/5xx) o começo do texto que a pessoa vê e a situação: **real** (chamou o gateway e tudo deu 2xx/3xx),\n\
         **sem rota** (não chamou nada: só faz sentido em aba local, como Temas; senão é casca) ou\n\
         **erro**.\n\n\
         | Aba | Classe | Rotas chamadas ao abrir | Teste | Situação | O que aparece |\n|---|---|---|---|---|---|\n",
    );
    for a in abas.iter().filter(|a| a.classe.starts_with("tab-")) {
        let mut rotas: Vec<String> = a
            .requisicoes
            .iter()
            .filter(|r| !r.caminho.starts_with("/api/v1/events"))
            .map(|r| {
                let st = match (&r.falha, r.status) {
                    (Some(_), _) => "falhou".to_string(),
                    (None, Some(s)) => s.to_string(),
                    (None, None) => "aberta".into(),
                };
                format!("`{}` {st}", r.rota())
            })
            .collect();
        rotas.sort();
        rotas.dedup();
        let texto: String = a
            .texto
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(140)
            .collect();
        s.push_str(&format!(
            "| {} | `{}` | {} | {} | {} | {} |\n",
            rotulo(a.chave),
            a.classe,
            if rotas.is_empty() {
                "nenhuma".into()
            } else {
                rotas.join("<br>")
            },
            if a.ok() { "ok" } else { "erro" },
            a.situacao(),
            texto.replace('|', "\\|"),
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aba(rotas: &[(&str, Option<u16>)]) -> Aba {
        Aba {
            classe: "tab-x",
            chave: "tab.chat",
            erros_console: Vec::new(),
            requisicoes: rotas
                .iter()
                .map(|(c, s)| Requisicao {
                    metodo: "GET".into(),
                    caminho: (*c).into(),
                    status: *s,
                    falha: None,
                })
                .collect(),
            erros_teste: Vec::new(),
            tempo_ms: 0,
            texto: String::new(),
        }
    }

    #[test]
    fn situacao_separa_real_sem_rota_e_erro() {
        assert_eq!(aba(&[("/api/v1/goals", Some(200))]).situacao(), "real");
        // Só o fluxo de eventos não conta: painel que não busca nada é possível casca.
        assert_eq!(aba(&[("/api/v1/events", Some(200))]).situacao(), "sem rota");
        assert_eq!(aba(&[]).situacao(), "sem rota");
        assert_eq!(aba(&[("/api/v1/goals", Some(404))]).situacao(), "erro");
        let mut a = aba(&[("/api/v1/goals", Some(200))]);
        a.erros_console.push("SEVERE x".into());
        assert_eq!(a.situacao(), "erro");
    }
}
