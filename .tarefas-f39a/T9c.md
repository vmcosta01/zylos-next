Você escreve mudanças em Rust para o projeto zylos-next (agente de IA em Rust). Responda SÓ com blocos de edição, sem reescrever arquivos inteiros, neste formato exato (um bloco por trecho):

=== ARQUIVO: caminho/do/arquivo.rs
<<<<<<< BUSCAR
(trecho EXATO que existe hoje, copiado do contexto abaixo, 2 a 8 linhas, único no arquivo)
=======
(trecho novo)
>>>>>>> TROCAR

Regras: comentários em português; nada de unwrap() fora de testes; o código precisa compilar e passar no clippy -D warnings; não invente funções que não estão no contexto; seja econômico (resposta inteira abaixo de 2000 tokens).

# Tarefa T9c (F39.24 + F39.25, ligação 3 de 3): a compactação mede quanto o resumo preservou e recusa resumo ruim

Já existe `crate::fidelidade` (importável como `fidelidade::...` em lib.rs):
```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Fidelidade { pub variation_rate: f64, pub matching_rate: f64, pub alignment_gap: f64, pub palavras_original: usize, pub palavras_comprimido: usize }
pub fn medir(original: &str, comprimido: &str) -> Fidelidade;
pub fn perdeu_demais(f: &Fidelidade, teto_variacao: f64, piso_casamento: f64) -> bool;
pub fn limites_do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> (f64, f64); // ZYLOS_COMPACTAR_TETO_VARIACAO / _PISO_CASAMENTO
```
Em `compactar_ate` (lib.rs), depois que `resumir(...)` devolve `Some((resumo, uso))`, e ANTES de trocar as partes da mensagem `i` pelo resumo:
1. Meça `let f = fidelidade::medir(&textos.join("\n"), &resumo);` e leia os limites com `fidelidade::limites_do_ambiente(&|k| std::env::var(k).ok())`.
2. Se `fidelidade::perdeu_demais(&f, teto, piso)`: NÃO ponha o resumo na conversa (o texto inteiro já está no arquivo da execução e a conversa já mostra o marcador `[arquivado chave=...]`); marque `recusado = true`. O gasto do resumo continua sendo somado (o modelo foi chamado).
3. Senão, segue como hoje (troca pelas partes `RESUMIDO ...`).
4. No passo `TipoPasso::Compactacao` (o `json!` com "removidos", "resumiu", "motivo", "foco"), acrescente `"fidelidade": f_opt` (Option<Fidelidade>, None quando não houve resumo) e `"resumo_recusado": recusado`.
5. Acrescente um teste no arquivo `crates/zylos-agente/src/fidelidade.rs` (dentro de `mod testes`, âncora `    use super::*;`) chamado `resumo_que_inventa_e_recusado_com_limites_padrao`: original com 30 palavras técnicas variadas, resumo com outras 20 palavras que não estão no original → `perdeu_demais` com os padrões é true; resumo que copia 15 palavras importantes do original → false.

Código atual em compactar_ate:
```rust
        let mut resumiu = false;
        // Camada 2: o que ainda não foi para a memória vai agora (podados já foram).
        let novos: Vec<String> = textos
            .iter()
            .filter(|t| !t.contains(PODADO))
            .cloned()
            .collect();
        self.guardar_na_memoria(e, &novos).await;
        if let (Some(r), Some(i), false) = (&self.resumidor, primeiro, textos.is_empty()) {
            if let Some((resumo, uso)) = resumir(r.as_ref(), &textos, foco).await {
                if let Some(u) = &uso {
                    e.gasto.somar_uso(u);
                    if let Some(c) = self
                        .precificador
                        .as_ref()
                        .and_then(|p| p.custo_usd(r.provedor(), r.modelo(), u))
                    {
                        e.gasto.somar_custo(c);
                    }
                }
                if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
                    *partes = vec![Parte::texto(format!("{RESUMIDO} {resumo}"))];
                    resumiu = true;
                }
            }
        }
        if removidos > 0 {
            tirar_raciocinio(e);
            let i = e.novo_passo(
                TipoPasso::Compactacao,
                json!({ "removidos": removidos, "resumiu": resumiu, "motivo": motivo, "foco": foco }),
            );
            e.fechar_passo(i);
            self.emitir(&EventoAgente::Compactou { removidos }, e).await;
            self.ganchos_contexto(e, zylos_ganchos::Evento::DepoisCompactar)
                .await;
        }
        removidos
    }
}

/// Depois de mexer no histórico, o raciocínio assinado não vale mais: a Anthropic recusa
/// (400) blocos `thinking` de uma conversa que não é mais a que os gerou. Tira todos.
```
