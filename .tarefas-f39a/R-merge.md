Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Este PR (F39 grupo A: economia de contexto) acabou de receber o master, que trouxe código novo nos mesmos pontos: a ferramenta interna `contexto.recuperar` (F39.21, CCR), avisos de espera do provedor durante o pensar (F34.10, `AVISOS_ESPERA.scope`), o juiz de risco que marca esquemas de ferramentas arriscadas, e a dependência `image` opcional da feature `ocr` (agora obrigatória, porque o orçamento de imagem precisa dela).

Revise SÓ a resolução dos conflitos abaixo (diff do resultado contra o master, nos arquivos que tiveram conflito). Procure: código do master perdido ou duplicado; a chamada ao modelo usando a versão minificada (`sis_uso`, `msgs_uso`) sem perder o laço de avisos de espera nem o cancelamento; as duas ferramentas internas (`contexto.recuperar` e `contexto.recuperar_faixa`) tratadas sem se atrapalhar; feature `ocr` ainda funcionando; qualquer coisa que não compile ou falhe no clippy -D warnings.

Primeira linha exatamente `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`. Depois só problemas reais, numerados, com gravidade, onde e a correção exata curta. Não invente problemas. Resposta abaixo de 1500 tokens.

## Diff (resultado do merge contra o master, só arquivos que tiveram conflito)
```diff
diff --git a/crates/zylos-agente/src/lib.rs b/crates/zylos-agente/src/lib.rs
index 167b3237..43cf775f 100644
--- a/crates/zylos-agente/src/lib.rs
+++ b/crates/zylos-agente/src/lib.rs
@@ -14,11 +14,13 @@ pub mod ablacao;
 pub mod afiar;
 pub mod agui;
 pub mod ajudantes;
+pub mod arquivo_contexto;
 pub mod arriscada;
 pub mod assinaturas;
 pub mod avaliacao;
 pub mod barreira_memoria;
 pub mod cache_pedidos;
+pub mod cache_prefixo;
 pub mod catalogo_memoria;
 pub mod ccr;
 pub mod cerebro;
@@ -32,8 +34,10 @@ pub mod coordenacao;
 pub mod cuidadoso;
 pub mod duravel;
 pub mod efeitos;
+pub mod estimador;
 pub mod experiencia;
 pub mod ferramentas_texto;
+pub mod fidelidade;
 pub mod fila;
 pub mod formato;
 pub mod ganchos;
@@ -46,6 +50,7 @@ pub mod legendas;
 pub mod leitor_offline;
 pub mod limites_ambiente;
 pub mod mascara_provedor;
+pub mod minificar;
 pub mod modos;
 pub mod objetivo;
 pub mod observacoes;
@@ -365,6 +370,8 @@ impl Execucao {
             condicao_termino: None,
             voltas_condicao: 0,
             ultima_chamada_modelo: None,
+            arquivo_contexto: Default::default(),
+            cache_prompt: Default::default(),
             pre_parada: Default::default(),
             reprovacoes_verificador: 0,
             erros_seguidos: 0,
@@ -2054,6 +2061,8 @@ impl Agente {
                     .any(|r| !r.contains('(') && casa_padrao(r, &d.nome))
             })
             .collect();
+        // F39.5: a cópia que vai ao provedor sai minificada; o histórico não muda.
+        let nivel_min = minificar::Nivel::do_ambiente(&|k| std::env::var(k).ok());
         if self.juiz_risco.is_some() {
             for d in &mut definicoes {
                 if self
@@ -2110,6 +2119,8 @@ impl Agente {
             }
             self.aplicar_orientacoes(e).await;
             self.aconselhar_se_travado(e).await;
+            // F39.18: o limite de contexto.recuperar_faixa vale por passo.
+            e.arquivo_contexto.novo_turno();
             self.compactar_pedido(e).await;
             self.compactar_ocioso(e).await;
             self.compactar_se_preciso(e).await;
@@ -2127,6 +2138,17 @@ impl Agente {
 
             let restante = Duration::from_secs_f64((max - e.gasto.segundos_ativos).max(0.0));
             let sistema = sistema_do_modo(e);
+            let minificado = (nivel_min != minificar::Nivel::Desligado)
+                .then(|| minificar::minificar_mensagens(&sistema, &e.mensagens, nivel_min));
+            let relatorio_min = minificado.as_ref().map(|(_, _, r)| *r);
+            let (sis_uso, msgs_uso): (&str, &[Mensagem]) = match &minificado {
+                Some((s, m, _)) => (s, m),
+                None => (&sistema, &e.mensagens),
+            };
+            // F39.19: quanto do prefixo enviado é igual ao da chamada anterior.
+            let comparacao = e.cache_prompt.comparar(sis_uso, msgs_uso);
+            let imp_sis = cache_prefixo::impressao_sistema(sis_uso);
+            let imp_msgs: Vec<String> = msgs_uso.iter().map(cache_prefixo::impressao).collect();
             // F34.10: avisos de "esperando o provedor até HH:MM" saem durante o pensar.
             let resposta = {
                 let (tx_espera, mut rx_espera) = tokio::sync::mpsc::unbounded_channel();
@@ -2134,7 +2156,7 @@ impl Agente {
                     restante,
                     cerebro::AVISOS_ESPERA.scope(
                         tx_espera,
-                        self.cerebro.pensar(&sistema, &e.mensagens, &definicoes),
+                        self.cerebro.pensar(sis_uso, msgs_uso, &definicoes),
                     ),
                 );
                 tokio::pin!(pensar);
@@ -2210,6 +2232,14 @@ impl Agente {
             }
 
             e.gasto.chamadas_modelo += 1;
+            let (u_ent, u_lido, u_escr) = resposta
+                .uso
+                .as_ref()
+                .map(|u| (u.entrada, u.cache_lido, u.cache_escrito))
+                .unwrap_or_default();
+            e.cache_prompt
+                .registrar_impressoes(imp_sis, imp_msgs, u_ent, u_lido, u_escr);
+            let taxa = e.cache_prompt.taxa_acerto();
             let custo = resposta.uso.as_ref().and_then(|u| {
                 e.gasto.somar_uso(u);
                 self.precificador
@@ -2227,6 +2257,18 @@ impl Agente {
                     "chamadas": resposta.chamadas.len(),
                     "provedor": self.cerebro.provedor(),
                     "modelo": self.cerebro.modelo(),
+                    "minificacao": relatorio_min.map(|r| json!({
+                        "nivel": nivel_min,
+                        "caracteres_antes": r.caracteres_antes,
+                        "caracteres_depois": r.caracteres_depois,
+                        "tokens_poupados": r.tokens_poupados(),
+                    })),
+                    "cache": json!({
+                        "prefixo_estavel": comparacao.prefixo_estavel,
+                        "primeira_edicao": comparacao.primeira_edicao,
+                        "sistema_mudou": comparacao.sistema_mudou,
+                        "taxa_acerto": taxa,
+                    }),
                 });
             }
             let pensado = resposta.raciocinio();
@@ -3189,6 +3231,16 @@ impl Agente {
                         .map_err(ErroFerramenta::falhou)
                     });
                 prontos.insert(c.id.clone(), r);
+            } else if c.nome == zylos_ferramentas::CONTEXTO_RECUPERAR_FAIXA
+                && !prontos.contains_key(&c.id)
+            {
+                let r = match self.ferramentas.validar(&c.nome, &c.argumentos) {
+                    Err(err) => Err(err),
+                    Ok(()) => arquivo_contexto::executar(&mut e.arquivo_contexto, &c.argumentos)
+                        .map(Saida::texto)
+                        .map_err(ErroFerramenta::falhou),
+                };
+                prontos.insert(c.id.clone(), r);
             } else if c.nome == zylos_ferramentas::PLANO_APRESENTAR && !prontos.contains_key(&c.id)
             {
                 let r = self.ferramentas.validar(&c.nome, &c.argumentos).map(|()| {
@@ -3928,7 +3980,7 @@ impl Agente {
                 if let [Parte::Texto { texto }] = partes.as_slice() {
                     if texto.chars().count() > PODA_ACIMA_DE
                         && !texto.contains(PODADO)
-                        && texto != COMPACTADO
+                        && !texto.starts_with(COMPACTADO)
                         && !texto.starts_with(RESUMIDO)
                     {
                         podar.push((i, texto.clone()));
@@ -3942,16 +3994,22 @@ impl Agente {
         let textos: Vec<String> = podar.iter().map(|(_, t)| t.clone()).collect();
         let guardou = self.guardar_na_memoria(e, &textos).await;
         let onde = if guardou {
-            "o conteúdo foi guardado na memória (use memoria.buscar)"
+            "o conteúdo foi guardado na memória (use memoria.buscar); "
         } else {
-            "o conteúdo inteiro está no rastro da execução"
+            ""
         };
         for (i, t) in &podar {
+            let id = match &e.mensagens[*i] {
+                Mensagem::ResultadoFerramenta { id_chamada, .. } => id_chamada.clone(),
+                _ => String::new(),
+            };
+            // F39.18: o texto inteiro fica no arquivo da execução, recuperável por faixa.
+            let marcador = arquivar_texto(e, &id, t, "poda");
             let total = t.chars().count();
             let comeco: String = t.chars().take(PODA_MANTEM).collect();
             if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[*i] {
                 *partes = vec![Parte::texto(format!(
-                    "{comeco}\n[... {} {PODADO}; {onde}]",
+                    "{comeco}\n[... {} {PODADO}; {onde}{marcador}]",
                     total.saturating_sub(PODA_MANTEM)
                 ))];
             }
@@ -4255,28 +4313,54 @@ impl Agente {
         let mut removidos = 0;
         let mut textos: Vec<String> = Vec::new();
         let mut primeiro: Option<usize> = None;
-        for i in 0..preservar {
+        // F39.17: sai primeiro o que o estimador diz ser menos relevante (`ZYLOS_ESTIMADOR=0`
+        // volta à ordem de posição). Falha do estimador = ordem de posição.
+        let usar_estimador = std::env::var("ZYLOS_ESTIMADOR")
+            .map(|v| v != "0" && !v.eq_ignore_ascii_case("desligado"))
+            .unwrap_or(true);
+        let ordem: Vec<usize> = if usar_estimador {
+            estimador::ordem_de_remocao(&e.mensagens, 4)
+        } else {
+            (0..preservar).collect()
+        };
+        for i in ordem {
             if tokens_estimados(e) <= alvo {
                 break;
             }
-            if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
-                let ja = matches!(partes.as_slice(), [Parte::Texto { texto }]
-                    if texto == COMPACTADO || texto.starts_with(RESUMIDO));
-                if !ja {
+            let (id, inteiro) = match &e.mensagens[i] {
+                Mensagem::ResultadoFerramenta {
+                    partes, id_chamada, ..
+                } => {
+                    let ja = matches!(partes.as_slice(), [Parte::Texto { texto }]
+                        if texto.starts_with(COMPACTADO) || texto.starts_with(RESUMIDO));
+                    if ja {
+                        continue;
+                    }
+                    let mut inteiro: Vec<&str> = Vec::new();
                     for p in partes.iter() {
                         if let Parte::Texto { texto } = p {
                             textos.push(texto.chars().take(4_000).collect());
+                            inteiro.push(texto);
                         }
                     }
-                    *partes = vec![Parte::texto(COMPACTADO)];
-                    primeiro.get_or_insert(i);
-                    removidos += 1;
-                    // F37.2: instruções que vinham nesses resultados voltam no próximo toque.
-                    e.instrucoes_tocadas.clear();
+                    (id_chamada.clone(), inteiro.join("\n"))
                 }
+                _ => continue,
+            };
+            // F39.18: o texto inteiro fica no arquivo da execução, recuperável por faixa.
+            let marcador = arquivar_texto(e, &id, &inteiro, motivo);
+            if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
+                *partes = vec![Parte::texto(format!("{COMPACTADO} {marcador}"))];
+                primeiro.get_or_insert(i);
+                removidos += 1;
+                // F37.2: instruções que vinham nesses resultados voltam no próximo toque.
+                e.instrucoes_tocadas.clear();
             }
         }
         let mut resumiu = false;
+        // F39.24/25: quanto o resumo preservou; resumo que perdeu demais não entra.
+        let mut recusado = false;
+        let mut f_opt: Option<fidelidade::Fidelidade> = None;
         // Camada 2: o que ainda não foi para a memória vai agora (podados já foram).
         let novos: Vec<String> = textos
             .iter()
@@ -4296,7 +4380,13 @@ impl Agente {
                         e.gasto.somar_custo(c);
                     }
                 }
-                if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
+                let f = fidelidade::medir(&textos.join("\n"), &resumo);
+                let (teto, piso) = fidelidade::limites_do_ambiente(&|k| std::env::var(k).ok());
+                f_opt = Some(f);
+                if fidelidade::perdeu_demais(&f, teto, piso) {
+                    // O texto inteiro já está no arquivo da execução e a conversa mostra o marcador.
+                    recusado = true;
+                } else if let Mensagem::ResultadoFerramenta { partes, .. } = &mut e.mensagens[i] {
                     *partes = vec![Parte::texto(format!("{RESUMIDO} {resumo}"))];
                     resumiu = true;
                 }
@@ -4306,7 +4396,11 @@ impl Agente {
             tirar_raciocinio(e);
             let i = e.novo_passo(
                 TipoPasso::Compactacao,
-                json!({ "removidos": removidos, "resumiu": resumiu, "motivo": motivo, "foco": foco }),
+                json!({
+                    "removidos": removidos, "resumiu": resumiu, "motivo": motivo, "foco": foco,
+                    "fidelidade": f_opt, "resumo_recusado": recusado,
+                    "ordem": if usar_estimador { "estimador" } else { "posicao" },
+                }),
             );
             e.fechar_passo(i);
             self.emitir(&EventoAgente::Compactou { removidos }, e).await;
@@ -4328,6 +4422,32 @@ fn tirar_raciocinio(e: &mut Execucao) {
 }
 
 const COMPACTADO: &str = "[resultado antigo removido para caber no contexto]";
+
+/// Procura o nome da ferramenta que gerou a chamada com `id_chamada` (F39.18).
+fn nome_da_ferramenta(mensagens: &[Mensagem], id_chamada: &str) -> String {
+    for m in mensagens {
+        if let Mensagem::Assistente { chamadas, .. } = m {
+            if let Some(c) = chamadas.iter().find(|c| c.id == id_chamada) {
+                return c.nome.clone();
+            }
+        }
+    }
+    "?".to_string()
+}
+
+/// Arquiva o texto inteiro na execução e devolve o marcador para pôr na conversa (F39.18).
+fn arquivar_texto(e: &mut Execucao, id_chamada: &str, texto: &str, motivo: &str) -> String {
+    let ferramenta = nome_da_ferramenta(&e.mensagens, id_chamada);
+    let chave = e
+        .arquivo_contexto
+        .arquivar(id_chamada, &ferramenta, texto, motivo);
+    e.arquivo_contexto
+        .itens
+        .iter()
+        .find(|item| item.chave == chave)
+        .map(arquivo_contexto::ArquivoContexto::marcador)
+        .unwrap_or_default()
+}
 /// Marca de um resultado podado (camada 1 do F35.8).
 const PODADO: &str = "caracteres podados do contexto";
 /// Resultado maior que isso (em caracteres), fora das últimas mensagens, é podado.
diff --git a/crates/zylos-ferramentas/Cargo.toml b/crates/zylos-ferramentas/Cargo.toml
index 7a6e7024..d9941bea 100644
--- a/crates/zylos-ferramentas/Cargo.toml
+++ b/crates/zylos-ferramentas/Cargo.toml
@@ -27,6 +27,7 @@ sha2 = { workspace = true }
 hex = { workspace = true }
 regex = "1"
 base64 = "0.22"
+image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }
 serde_yaml = "0.9"
 zylos-search-mcp = { workspace = true }
 reqwest = { version = "0.12", features = ["json"] }
@@ -47,7 +48,6 @@ zylos-browser = { workspace = true, optional = true }
 # F29 29.D2: OCR local (feature `ocr`); versões fixas porque a medida grava a versão.
 ocrs = { version = "=0.14.0", optional = true }
 rten = { version = "=0.28.0", optional = true }
-image = { version = "0.25", default-features = false, features = ["png"], optional = true }
 
 [features]
 # codigo.executar (Docker, Podman, WASM, WSL), codigo.executar_wasm. Puxa o zylos-sandbox.
@@ -55,7 +55,7 @@ codigo = ["dep:zylos-sandbox", "dep:zylos-risco-comando", "dep:png"]
 memoria = ["dep:zylos-memory-system", "dep:zylos-rag"]
 navegador = ["dep:zylos-browser"]
 # mobile.*: lê o texto da captura quando o alvo não está na árvore (modelos em ZYLOS_OCR_MODELOS).
-ocr = ["dep:ocrs", "dep:rten", "dep:image"]
+ocr = ["dep:ocrs", "dep:rten"]
 
 [dev-dependencies]
 tokio = { workspace = true }
diff --git a/crates/zylos-ferramentas/src/embutidas/internas.rs b/crates/zylos-ferramentas/src/embutidas/internas.rs
index d7edbbc2..166ed055 100644
--- a/crates/zylos-ferramentas/src/embutidas/internas.rs
+++ b/crates/zylos-ferramentas/src/embutidas/internas.rs
@@ -16,12 +16,19 @@ pub const DELEGAR: &str = "agente.delegar";
 pub const PLANO_APRESENTAR: &str = "plano.apresentar";
 /// F39.21: trechos exatos de uma saída grande que o laço guardou sem perda (`<<ccr:...>>`).
 pub const CONTEXTO_RECUPERAR: &str = "contexto.recuperar";
+/// F39.18: lê de volta uma faixa do conteúdo que a compactação tirou da conversa.
+pub const CONTEXTO_RECUPERAR_FAIXA: &str = "contexto.recuperar_faixa";
 
 /// O laço do agente trata esta ferramenta por dentro?
 pub fn interna(nome: &str) -> bool {
     matches!(
         nome,
-        PLANO_ESCREVER | PLANO_ATUALIZAR | PLANO_APRESENTAR | DELEGAR | CONTEXTO_RECUPERAR
+        PLANO_ESCREVER
+            | PLANO_ATUALIZAR
+            | PLANO_APRESENTAR
+            | DELEGAR
+            | CONTEXTO_RECUPERAR
+            | CONTEXTO_RECUPERAR_FAIXA
     )
 }
 
@@ -126,6 +133,28 @@ impl Interna {
         Self::delegar_para(&[])
     }
 
+    /// F39.18: recupera uma faixa do arquivo de contexto da execução.
+    pub fn contexto_recuperar_faixa() -> Self {
+        Interna {
+            perfil: Perfil::novo(
+                CONTEXTO_RECUPERAR_FAIXA,
+                "Lê de volta, por chave, uma faixa de linhas (de, ate) ou as linhas com um termo, do conteúdo que a compactação tirou da conversa (aparece como [arquivado chave=...]). Limite de 4 pedidos e 12 mil caracteres por passo.",
+                json!({
+                    "type": "object",
+                    "properties": {
+                        "chave": {"type": "string", "pattern": "^a[0-9a-f]{16}$"},
+                        "de": {"type": "integer", "minimum": 1},
+                        "ate": {"type": "integer", "minimum": 1},
+                        "termo": {"type": "string", "minLength": 1, "maxLength": 200}
+                    },
+                    "required": ["chave"],
+                    "additionalProperties": false
+                }),
+                Efeito::Leitura,
+            ),
+        }
+    }
+
     /// `agente.delegar` com os bots que existem nesta instalação: o esquema só aceita esses
     /// nomes em `perfil` e a descrição os lista, para o modelo não inventar um (B14). Lista
     /// vazia = qualquer nome (o registro de referência e quem não sabe os bots).
diff --git a/crates/zylos-ferramentas/src/embutidas/mod.rs b/crates/zylos-ferramentas/src/embutidas/mod.rs
index d649d009..64f89342 100644
--- a/crates/zylos-ferramentas/src/embutidas/mod.rs
+++ b/crates/zylos-ferramentas/src/embutidas/mod.rs
@@ -12,8 +12,8 @@ pub use humano::{
     PEDIDOS, PERGUNTA, SEGREDO,
 };
 pub use internas::{
-    interna, Interna, CONTEXTO_RECUPERAR, DELEGAR, PLANO_APRESENTAR, PLANO_ATUALIZAR,
-    PLANO_ESCREVER,
+    interna, Interna, CONTEXTO_RECUPERAR, CONTEXTO_RECUPERAR_FAIXA, DELEGAR, PLANO_APRESENTAR,
+    PLANO_ATUALIZAR, PLANO_ESCREVER,
 };
 pub use matematica::{avaliar, Calculadora};
 pub use relogio::Relogio;
@@ -32,6 +32,7 @@ pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
         Arc::new(Interna::plano_escrever()),
         Arc::new(Interna::plano_atualizar()),
         Arc::new(Interna::plano_apresentar()),
+        Arc::new(Interna::contexto_recuperar_faixa()),
         Arc::new(Interna::delegar()),
         Arc::new(Interna::contexto_recuperar()),
     ]
diff --git a/crates/zylos-ferramentas/src/lib.rs b/crates/zylos-ferramentas/src/lib.rs
index d07c7e98..0b5f9109 100644
--- a/crates/zylos-ferramentas/src/lib.rs
+++ b/crates/zylos-ferramentas/src/lib.rs
@@ -20,14 +20,15 @@ pub mod grafo;
 pub mod http;
 pub mod idempotencia;
 pub mod lsp;
+pub mod orcamento_imagem;
 pub mod orquestradores;
 #[cfg(feature = "codigo")]
 pub mod plugins_wasm;
 pub mod retomada;
 pub mod video;
 pub use embutidas::{
-    interna, pedido_humano, CONTEXTO_RECUPERAR, CONTROLE, DELEGAR, LOGIN, PEDIDOS, PERGUNTA,
-    PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER, SEGREDO,
+    interna, pedido_humano, CONTEXTO_RECUPERAR, CONTEXTO_RECUPERAR_FAIXA, CONTROLE, DELEGAR, LOGIN,
+    PEDIDOS, PERGUNTA, PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER, SEGREDO,
 };
 #[cfg(feature = "memoria")]
 pub mod documentos;
@@ -651,13 +652,91 @@ impl Registro {
             biased;
             _ = ctx.cancelar.cancelled() => Err(ErroFerramenta::Cancelada),
             r = tokio::time::timeout(limite, e.ferramenta.executar(argumentos, ctx)) => match r {
-                Ok(r) => r,
+                Ok(Ok(saida)) => Ok(orcar_imagens(saida).await),
+                Ok(Err(e)) => Err(e),
                 Err(_) => Err(ErroFerramenta::TempoEsgotado(limite.as_secs_f64())),
             },
         }
     }
 }
 
+/// F39.92: aplica o orçamento de imagem (`orcamento_imagem`) à saída de uma ferramenta. Sem
+/// imagem, devolve igual. Os textos ficam onde estavam, cada imagem mantida volta à posição de
+/// origem e, se algo foi cortado ou reduzido, um texto com o resumo vai no fim.
+pub async fn orcar_imagens(saida: Saida) -> Saida {
+    use orcamento_imagem::{ImagemB64, Orcamento};
+    if !saida
+        .partes
+        .iter()
+        .any(|p| matches!(p, Parte::Imagem { .. }))
+    {
+        return saida;
+    }
+    let orcamento = Orcamento::do_ambiente(&|n| std::env::var(n).ok());
+    let imagens: Vec<ImagemB64> = saida
+        .partes
+        .iter()
+        .filter_map(|p| match p {
+            Parte::Imagem { mime, base64 } => Some(ImagemB64 {
+                mime: mime.clone(),
+                base64: base64.clone(),
+            }),
+            _ => None,
+        })
+        .collect();
+    let (mantidas, relatorio) =
+        match tokio::task::spawn_blocking(move || orcamento_imagem::aplicar(imagens, &orcamento))
+            .await
+        {
+            Ok(r) => r,
+            Err(e) => {
+                // Falha no processamento: as imagens saem (não entram inteiras no contexto).
+                tracing::warn!("orçamento de imagem falhou: {e}");
+                let mut partes: Vec<Parte> = saida
+                    .partes
+                    .into_iter()
+                    .filter(|p| !matches!(p, Parte::Imagem { .. }))
+                    .collect();
+                partes.push(Parte::texto(
+                    "[imagens removidas: falha ao processar o orçamento de imagem]",
+                ));
+                return Saida {
+                    partes,
+                    dados: saida.dados,
+                };
+            }
+        };
+    let descartadas: std::collections::HashSet<usize> =
+        relatorio.descartadas.iter().copied().collect();
+    let mut mantidas = mantidas.into_iter();
+    let mut partes = Vec::with_capacity(saida.partes.len() + 1);
+    let mut n_imagem = 0;
+    for parte in saida.partes {
+        if matches!(parte, Parte::Imagem { .. }) {
+            let i = n_imagem;
+            n_imagem += 1;
+            if descartadas.contains(&i) {
+                continue;
+            }
+            if let Some(m) = mantidas.next() {
+                partes.push(Parte::Imagem {
+                    mime: m.mime,
+                    base64: m.base64,
+                });
+            }
+        } else {
+            partes.push(parte);
+        }
+    }
+    if let Some(r) = relatorio.resumo() {
+        partes.push(Parte::texto(r));
+    }
+    Saida {
+        partes,
+        dados: saida.dados,
+    }
+}
+
 fn validar_com(v: &JSONSchema, argumentos: &Value) -> Result<(), ErroFerramenta> {
     if let Err(erros) = v.validate(argumentos) {
         let msgs: Vec<String> = erros
@@ -774,6 +853,57 @@ pub fn referencia_markdown(reg: &Registro) -> String {
 #[cfg(test)]
 mod tests {
     use super::*;
+
+    fn png_56() -> String {
+        use base64::Engine;
+        let mut buf = Vec::new();
+        image::DynamicImage::ImageRgb8(image::RgbImage::new(56, 56))
+            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
+            .unwrap();
+        base64::engine::general_purpose::STANDARD.encode(&buf)
+    }
+
+    #[tokio::test]
+    async fn chamar_corta_imagens_demais() {
+        let b64 = png_56();
+        let mut partes = vec![Parte::texto("texto inicial")];
+        partes.extend((0..30).map(|_| Parte::Imagem {
+            mime: "image/png".into(),
+            base64: b64.clone(),
+        }));
+        let r = orcar_imagens(Saida {
+            partes,
+            dados: None,
+        })
+        .await;
+        assert!(matches!(&r.partes[0], Parte::Texto { texto } if texto == "texto inicial"));
+        let n = r
+            .partes
+            .iter()
+            .filter(|p| matches!(p, Parte::Imagem { .. }))
+            .count();
+        assert_eq!(n, 20);
+        match r.partes.last() {
+            Some(Parte::Texto { texto }) => assert!(texto.contains("descartadas"), "{texto}"),
+            outra => panic!("esperava o resumo no fim: {outra:?}"),
+        }
+    }
+
+    #[tokio::test]
+    async fn orcar_imagens_sem_corte_nao_muda() {
+        let s = Saida {
+            partes: vec![
+                Parte::Imagem {
+                    mime: "image/png".into(),
+                    base64: png_56(),
+                },
+                Parte::texto("depois"),
+            ],
+            dados: None,
+        };
+        let r = orcar_imagens(s.clone()).await;
+        assert_eq!(r.partes, s.partes);
+    }
     use serde_json::json;
 
     struct Lenta;
diff --git a/crates/zylos-grafo-codigo/src/lib.rs b/crates/zylos-grafo-codigo/src/lib.rs
index 4b0a6ebd..d9d4bf4f 100644
--- a/crates/zylos-grafo-codigo/src/lib.rs
+++ b/crates/zylos-grafo-codigo/src/lib.rs
@@ -4,8 +4,10 @@ mod ling_outras;
 mod ling_rust;
 mod resolver;
 
+pub mod empacotar;
 pub mod impacto;
 pub mod manual;
+pub mod ranking;
 pub use impacto::*;
 
 use serde::Serialize;
```
