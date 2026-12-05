Você escreve mudanças em Rust para o projeto zylos-next (agente de IA em Rust). Responda SÓ com blocos de edição, sem reescrever arquivos inteiros, neste formato exato (um bloco por trecho):

=== ARQUIVO: caminho/do/arquivo.rs
<<<<<<< BUSCAR
(trecho EXATO que existe hoje, copiado do contexto abaixo, 2 a 8 linhas, único no arquivo)
=======
(trecho novo)
>>>>>>> TROCAR

Regras: comentários em português; nada de unwrap() fora de testes; o código precisa compilar e passar no clippy -D warnings; não invente funções que não estão no contexto; seja econômico (resposta inteira abaixo de 2000 tokens).

# Tarefa T9b (F39.18, ligação 2 de 3): poda e compactação arquivam o texto inteiro

Hoje, quando o contexto enche, a poda (`podar_resultados_velhos`) corta resultados velhos deixando os primeiros 600 caracteres, e a compactação (`compactar_ate`) troca o resultado por `COMPACTADO` (guarda no máximo 4000 caracteres na memória do bot). O texto inteiro some da conversa. A execução agora tem `e.arquivo_contexto: ArquivoContexto` (módulo `crate::arquivo_contexto`, já importável como `arquivo_contexto::...` em lib.rs), com:
```rust
impl ArquivoContexto {
    pub fn arquivar(&mut self, id_chamada: &str, ferramenta: &str, texto: &str, motivo: &str) -> String; // chave; idempotente
    pub fn marcador(a: &Arquivado) -> String; // "[arquivado chave=K linhas=N ferramenta=F: use contexto.recuperar_faixa para ler]"
    pub itens: Vec<Arquivado>, // Arquivado { chave, id_chamada, ferramenta, texto, linhas, motivo }
}
```
Faça:
1. Uma função livre nova em lib.rs (perto de `tirar_raciocinio`): `fn nome_da_ferramenta(mensagens: &[Mensagem], id_chamada: &str) -> String` que procura nas `Mensagem::Assistente { chamadas, .. }` a chamada com `id == id_chamada` e devolve o `nome` (ou `"?"`).
2. Uma função livre `fn arquivar_texto(e: &mut Execucao, id_chamada: &str, texto: &str, motivo: &str) -> String` que arquiva em `e.arquivo_contexto` e devolve o marcador do item arquivado (procure o item pela chave devolvida; se não achar, devolva string vazia).
3. Em `podar_resultados_velhos`: para cada resultado podado, arquive o texto INTEIRO (motivo "poda") e ponha o marcador no fim do texto podado, no lugar de "o conteúdo inteiro está no rastro da execução" quando não guardou na memória (quando guardou na memória, acrescente o marcador depois do aviso da memória). O texto podado continua contendo `PODADO` (outras partes do código dependem disso).
4. Em `compactar_ate`: guarde também o `id_chamada` de cada resultado que sai; arquive o texto INTEIRO de cada parte de texto (motivo = o `motivo` recebido); troque `*partes = vec![Parte::texto(COMPACTADO)]` por `Parte::texto(format!("{COMPACTADO} {marcador}"))`. A detecção de "já compactado" passa de `texto == COMPACTADO` para `texto.starts_with(COMPACTADO)`, e em `podar_resultados_velhos` o teste `texto != COMPACTADO` vira `!texto.starts_with(COMPACTADO)`. Atenção ao empréstimo: `e.mensagens[i]` está emprestado mutável no laço; colete (id, textos) primeiro, solte o empréstimo, arquive, e depois troque as partes.
5. Um teste de unidade novo no `mod testes` de lib.rs NÃO é necessário (o laço tem testes de integração); só garanta que compila.

Código atual:
```rust
    async fn podar_resultados_velhos(&self, e: &mut Execucao) {
        let ate = e.mensagens.len().saturating_sub(4);
        let mut podar: Vec<(usize, String)> = Vec::new();
        for (i, m) in e.mensagens.iter().enumerate().take(ate) {
            if let Mensagem::ResultadoFerramenta { partes, .. } = m {
                if let [Parte::Texto { texto }] = partes.as_slice() {
                    if texto.chars().count() > PODA_ACIMA_DE
                        && !texto.contains(PODADO)
                        && texto != COMPACTADO
                        && !texto.starts_with(RESUMIDO)
                    {
                        podar.push((i, texto.clone()));
                    }
                }
            }
        }
        if podar.is_empty() {
            return;
        }
        let textos: Vec<String> = podar.iter().map(|(_, t)| t.clone()).collect();
        let guardou = self.guardar_na_memoria(e, &textos).await;
        let onde = if guardou {
            "o conteúdo foi guardado na memória (use memoria.buscar)"
        } else {
            "o conteúdo inteiro está no rastro da execução"
        };
        for (i, t) in &podar {
            let total = t.chars().count();
            let comeco: String = t.chars().take(PODA_MANTEM).collect();
            if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[*i] {
                *partes = vec![Parte::texto(format!(
                    "{comeco}\n[... {} {PODADO}; {onde}]",
                    total.saturating_sub(PODA_MANTEM)
                ))];
            }
        }
        tirar_raciocinio(e);
        let i = e.novo_passo(
            TipoPasso::Compactacao,
            json!({ "camada": "poda", "podados": podar.len(), "na_memoria": guardou }),
        );
        e.fechar_passo(i);
    }
// ... (resto de podar_resultados_velhos e guardar_na_memoria sem mudança)
    async fn compactar_ate(
        &self,
        e: &mut Execucao,
        alvo: usize,
        foco: Option<&str>,
        motivo: &str,
    ) -> usize {
        self.ganchos_contexto(e, zylos_ganchos::Evento::AntesCompactar)
            .await;
        let preservar = e.mensagens.len().saturating_sub(4);
        let mut removidos = 0;
        let mut textos: Vec<String> = Vec::new();
        let mut primeiro: Option<usize> = None;
        for i in 0..preservar {
            if tokens_estimados(e) <= alvo {
                break;
            }
            if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
                let ja = matches!(partes.as_slice(), [Parte::Texto { texto }]
                    if texto == COMPACTADO || texto.starts_with(RESUMIDO));
                if !ja {
                    for p in partes.iter() {
                        if let Parte::Texto { texto } = p {
                            textos.push(texto.chars().take(4_000).collect());
                        }
                    }
                    *partes = vec![Parte::texto(COMPACTADO)];
                    primeiro.get_or_insert(i);
                    removidos += 1;
                    // F37.2: instruções que vinham nesses resultados voltam no próximo toque.
                    e.instrucoes_tocadas.clear();
                }
            }
        }
        let mut resumiu = false;
        // Camada 2: o que ainda não foi para a memória vai agora (podados já foram).
        let novos: Vec<String> = textos
            .iter()
            .filter(|t| !t.contains(PODADO))
// ... (resto de compactar_ate sem mudança)
3164:fn tirar_raciocinio(e: &mut Execucao) {
3165-    for m in e.mensagens.iter_mut() {
--
3172:const COMPACTADO: &str = "[resultado antigo removido para caber no contexto]";
```
