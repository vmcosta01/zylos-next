//! Limites de uso da conta (F16): execuções ao mesmo tempo, gasto por dia e sandboxes.

use leptos::prelude::*;
use serde::Deserialize;

use crate::gateway_http::get_json_detalhado;

#[derive(Debug, Clone, Default, Deserialize)]
struct Cota {
    #[serde(default)]
    max_simultaneas: Option<u32>,
    #[serde(default)]
    max_custo_diario_usd: Option<f64>,
    #[serde(default)]
    max_sandboxes: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct RespostaCotas {
    #[serde(default)]
    tenant: String,
    #[serde(default)]
    cota: Cota,
    #[serde(default)]
    uso: Uso,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Uso {
    #[serde(default)]
    simultaneas: u32,
    #[serde(default)]
    custo_hoje_usd: f64,
}

/// Um campo do formulário: o texto digitado e o erro dele, se houver.
#[derive(Clone, Default)]
struct Campo {
    texto: String,
    erro: Option<String>,
}

/// O que o formulário manda no PUT: só as chaves preenchidas.
#[derive(Debug, Clone, PartialEq, Default)]
struct CotaNova {
    max_simultaneas: Option<u32>,
    max_custo_diario_usd: Option<f64>,
    max_sandboxes: Option<u32>,
}

/// Lê um número inteiro positivo de um campo. Vazio é `Ok(None)` (sem limite próprio).
fn ler_inteiro(texto: &str) -> Result<Option<u32>, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Ok(None);
    }
    match texto.parse::<u32>() {
        Ok(n) if n > 0 => Ok(Some(n)),
        _ => Err(crate::t!(
            "Escreva um número maior que zero, ou deixe vazio.",
            "Enter a number greater than zero, or leave it empty."
        )
        .to_string()),
    }
}

/// Lê o gasto do dia: aceita vírgula ou ponto. Vazio é `Ok(None)` (sem limite próprio).
fn ler_gasto(texto: &str) -> Result<Option<f64>, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Ok(None);
    }
    let texto = texto.replace(',', ".");
    match texto.parse::<f64>() {
        Ok(n) if n.is_finite() && n > 0.0 => Ok(Some(n)),
        _ => Err(crate::t!(
            "Escreva um valor maior que zero, ou deixe vazio.",
            "Enter an amount greater than zero, or leave it empty."
        )
        .to_string()),
    }
}

/// Monta o corpo do PUT a partir dos três campos. `Err` traz o primeiro erro, para mostrar
/// ao lado do campo certo.
fn montar_cota(
    simultaneas: &str,
    gasto: &str,
    sandboxes: &str,
) -> Result<CotaNova, (usize, String)> {
    let max_simultaneas = ler_inteiro(simultaneas).map_err(|e| (0, e))?;
    let max_custo_diario_usd = ler_gasto(gasto).map_err(|e| (1, e))?;
    let max_sandboxes = ler_inteiro(sandboxes).map_err(|e| (2, e))?;
    Ok(CotaNova {
        max_simultaneas,
        max_custo_diario_usd,
        max_sandboxes,
    })
}

/// O gasto de hoje, com o limite ao lado quando há um.
fn texto_uso(uso: &Uso, max_custo_diario_usd: Option<f64>) -> String {
    let hoje = super::meu_mes::dinheiro(uso.custo_hoje_usd);
    let rodando = uso.simultaneas;
    match max_custo_diario_usd.map(super::meu_mes::dinheiro) {
        Some(max) => crate::tf!(
            "Hoje: {hoje} de {max}. Rodando agora: {rodando}.",
            "Today: {hoje} of {max}. Running now: {rodando}."
        ),
        None => crate::tf!(
            "Hoje: {hoje}, sem limite. Rodando agora: {rodando}.",
            "Today: {hoje}, no limit. Running now: {rodando}."
        ),
    }
}

/// Deixa o campo pronto para editar: número sem zeros à esquerda, gasto com vírgula.
fn texto_inicial(valor: Option<f64>) -> String {
    match valor {
        Some(v) if v.is_finite() => v.to_string().replace('.', ","),
        _ => String::new(),
    }
}

/// Deixa o campo pronto para editar: número sem zeros à esquerda.
fn texto_inicial_inteiro(valor: Option<u32>) -> String {
    valor.map(|n| n.to_string()).unwrap_or_default()
}

#[component]
pub fn PainelCotas() -> impl IntoView {
    let simultaneas = RwSignal::new(Campo::default());
    let gasto = RwSignal::new(Campo::default());
    let sandboxes = RwSignal::new(Campo::default());
    let tenant = RwSignal::new(String::new());
    let erro = RwSignal::new(None::<String>);
    let ocupado = RwSignal::new(false);
    let uso = RwSignal::new(None::<String>);

    // Fechar a tela no meio do pedido derruba os sinais: depois do `await`, só `try_`.
    let carregar = move || async move {
        match get_json_detalhado::<RespostaCotas>("/api/v1/cotas").await {
            Ok(r) => {
                let campo = |texto| Campo { texto, erro: None };
                simultaneas.try_set(campo(texto_inicial_inteiro(r.cota.max_simultaneas)));
                gasto.try_set(campo(texto_inicial(r.cota.max_custo_diario_usd)));
                sandboxes.try_set(campo(texto_inicial_inteiro(r.cota.max_sandboxes)));
                uso.try_set(Some(texto_uso(&r.uso, r.cota.max_custo_diario_usd)));
                tenant.try_set(r.tenant);
                erro.try_set(None);
            }
            Err(e) => {
                erro.try_set(Some(e));
            }
        }
    };
    leptos::task::spawn_local(carregar());

    let salvar = move |_| {
        let s = simultaneas.get_untracked();
        let g = gasto.get_untracked();
        let sb = sandboxes.get_untracked();
        let t = tenant.get_untracked();
        if t.trim().is_empty() {
            return;
        }
        match montar_cota(&s.texto, &g.texto, &sb.texto) {
            Ok(nova) => {
                ocupado.set(true);
                leptos::task::spawn_local(async move {
                    let caminho = format!("/api/v1/cotas/{}", crate::auth::url_encode(&t));
                    let corpo = serde_json::json!({
                        "max_simultaneas": nova.max_simultaneas,
                        "max_custo_diario_usd": nova.max_custo_diario_usd,
                        "max_sandboxes": nova.max_sandboxes,
                    });
                    match crate::gateway_http::put_json_detalhado::<_, serde_json::Value>(
                        &caminho, &corpo,
                    )
                    .await
                    {
                        Ok(_) => carregar().await,
                        Err(e) => {
                            erro.try_set(Some(e));
                        }
                    }
                    ocupado.try_set(false);
                });
            }
            Err((indice, mensagem)) => match indice {
                0 => simultaneas.update(|c| c.erro = Some(mensagem)),
                1 => gasto.update(|c| c.erro = Some(mensagem)),
                _ => sandboxes.update(|c| c.erro = Some(mensagem)),
            },
        }
    };

    view! {
        <div class="pref-corpo" data-teste="painel-cotas">
            <p class="muted">
                {crate::t!(
                    "Defina quanto a sua conta pode usar por dia. Campo vazio usa o limite geral da instalação, se houver.",
                    "Set how much your account can use per day. An empty field uses the installation-wide limit, if there is one."
                )}
            </p>
            {move || erro.get().map(|e| view! { <p class="error-banner" role="alert">{e}</p> })}
            {move || uso.get().map(|u| view! { <p data-teste="cota-uso">{u}</p> })}
            <div style="display:flex;flex-direction:column;gap:8px">
                <label style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                    {crate::t!("Execuções ao mesmo tempo", "Executions at the same time")}
                    <input class="input" data-teste="cota-simultaneas" inputmode="numeric"
                        prop:value=move || simultaneas.get().texto
                        on:input=move |ev| simultaneas.set(Campo { texto: event_target_value(&ev), erro: None }) />
                    {move || simultaneas.get().erro.map(|e| view! { <span role="alert" class="error-banner">{e}</span> })}
                </label>
                <label style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                    {crate::t!("Gasto por dia (US$)", "Daily spending (US$)")}
                    <input class="input" data-teste="cota-gasto" inputmode="decimal"
                        prop:value=move || gasto.get().texto
                        on:input=move |ev| gasto.set(Campo { texto: event_target_value(&ev), erro: None }) />
                    {move || gasto.get().erro.map(|e| view! { <span role="alert" class="error-banner">{e}</span> })}
                </label>
                <label style="display:flex;gap:6px;align-items:center;flex-wrap:wrap">
                    {crate::t!("Ambientes isolados ao mesmo tempo", "Isolated environments at the same time")}
                    <input class="input" data-teste="cota-sandboxes" inputmode="numeric"
                        prop:value=move || sandboxes.get().texto
                        on:input=move |ev| sandboxes.set(Campo { texto: event_target_value(&ev), erro: None }) />
                    {move || sandboxes.get().erro.map(|e| view! { <span role="alert" class="error-banner">{e}</span> })}
                </label>
                <button class="btn btn-sm" data-teste="cota-salvar" on:click=salvar disabled=move || ocupado.get() || tenant.get().is_empty()>
                    {crate::t!("Salvar", "Save")}
                </button>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inteiro_vazio_e_sem_limite() {
        assert_eq!(ler_inteiro(""), Ok(None));
        assert_eq!(ler_inteiro("  "), Ok(None));
    }

    #[test]
    fn inteiro_aceita_positivo_e_rejeita_zero_e_texto() {
        assert_eq!(ler_inteiro("3"), Ok(Some(3)));
        assert!(ler_inteiro("0").is_err());
        assert!(ler_inteiro("-1").is_err());
        assert!(ler_inteiro("dois").is_err());
        assert!(ler_inteiro("1.5").is_err());
    }

    #[test]
    fn gasto_aceita_virgula_e_ponto() {
        assert_eq!(ler_gasto("1,20"), Ok(Some(1.2)));
        assert_eq!(ler_gasto("1.20"), Ok(Some(1.2)));
        assert_eq!(ler_gasto(""), Ok(None));
        assert!(ler_gasto("0").is_err());
        assert!(ler_gasto("abc").is_err());
        assert!(ler_gasto("-2").is_err());
    }

    #[test]
    fn montar_cota_omite_vazios_e_marca_o_campo_ruim() {
        let ok = montar_cota("2", "5,00", "").unwrap();
        assert_eq!(ok.max_simultaneas, Some(2));
        assert_eq!(ok.max_custo_diario_usd, Some(5.0));
        assert_eq!(ok.max_sandboxes, None);
        assert_eq!(montar_cota("0", "", "").unwrap_err().0, 0);
        assert_eq!(montar_cota("2", "x", "").unwrap_err().0, 1);
        assert_eq!(montar_cota("2", "", "1.5").unwrap_err().0, 2);
    }

    #[test]
    fn texto_uso_mostra_hoje_e_o_teto() {
        let uso = Uso {
            simultaneas: 2,
            custo_hoje_usd: 1.2,
        };
        let t = texto_uso(&uso, Some(5.0));
        assert!(t.contains(&super::super::meu_mes::dinheiro(1.2)), "{t}");
        assert!(t.contains(&super::super::meu_mes::dinheiro(5.0)), "{t}");
        assert!(texto_uso(&uso, None).contains("sem limite"));
    }

    #[test]
    fn gasto_volta_ao_campo_como_se_digita() {
        assert_eq!(texto_inicial(Some(1234.5)), "1234,5");
        assert_eq!(ler_gasto(&texto_inicial(Some(1234.5))), Ok(Some(1234.5)));
        assert_eq!(texto_inicial(None), "");
    }
}
