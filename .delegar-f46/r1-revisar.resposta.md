<!-- modelo: deepseek-ai/DeepSeek-V4.1-Flash-1017[1m] -->
**Achados:**

1. **crates/zylos-pensar/src/falhas.rs:108 (`trecho_seguro`)** — **alta** — `mascarar(&sem, &Segredos::novo())` é chamado com um conjunto de segredos **vazio**, então a máscara de "outros segredos conhecidos" do egress nunca mascara nada; só a chave do bot (via `sem_chave`) e senhas de URL são removidas. Qualquer outro token/secret que o corpo do erro contenha passa reto. Correção: passar os `Segredos` reais registrados no contexto/egress (ou os segredos da sessão) em vez de `Segredos::novo()`.
2. **crates/zylos-ferramentas/src/patch.rs (`NoArmazem::gravar`/`apagar`)** — **média** — o caminho de armazém não passa por `pontos::guardar_antes`, desviando do aceite "fase 2 grava com pontos::guardar_antes": um patch aplicado via armazém não gera a foto antes. Correção: chamar `guardar_antes` (ou o equivalente do armazém) também em `NoArmazem::gravar`/`apagar`, ou documentar que o armazém versiona por si.

3. **crates/zylos-ferramentas/src/patch.rs:~`aplicar_trechos` (bloco da dica)** — **média** — quando a `dica` é encontrada em `j`, `procurar` passa a buscar só de `j` em diante; se `antes` ocorre em posição anterior ao `j` da dica (dica em texto distante do trecho), o trecho falha mesmo sendo aplicável. Correção: se `procurar` falhar a partir de `j`, tentar novamente de `0..=ultimo` (dica vira otimização, não restrição).
4. **crates/zylos-ferramentas/src/patch.rs:~`aplicar_em` (undo)** — **baixa** — o rollback é feito dentro de um `filter` com efeitos colaterais (`area.gravar`/`area.apagar` no predicado); funciona, mas é frágil e difícil de manter. Correção: loop `for` explícito que acumula as falhas de desfazer.

5. **crates/zylos-ferramentas/src/patch.rs (`Disco::gravar`)** — **baixa** — `create_dir_all` cria pastas que o rollback não remove (pasta vazia fica para trás, reconhecido só em teste). Correção: registrar pastas criadas na fase 2 e removê-las no undo se ficarem vazias, ou aceitar e documentar.

6. **crates/zylos-ferramentas/src/patch.rs:~`analisar`** — **baixa** — linhas não vazias **depois** de `*** End Patch` são silenciosamente ignoradas (`take(ultima)`); um patch truncado/colado com lixo extra é aceito sem avisar. Correção: erro de formato se houver conteúdo relevante após `*** End Patch`.

7. **crates/zylos-ferramentas/src/patch.rs:~`analisar` (ramo `*** End of File`)** — **baixa** — se o último trecho está vazio (só `@@`), o erro diz "*** End of File fora de um trecho", mensagem imprecisa. Correção: distinguir "trecho vazio" de "fora de operação".

8. **crates/zylos-pensar/src/falhas.rs:~`trecho_com_pedido`** — **baixa** — o `(pedido ...)` é acrescentado **depois** de `cortar`, então o texto final pode exceder o limite de corte em ~20 bytes. Correção: acrescentar o id antes de cortar (o id é seguro e curto) ou contar o extra no limite.

9. **crates/zylos-pensar/src/falhas.rs:~`id_pedido`** — **baixa** — a checagem `k.contains(texto) || texto.contains(k)` é sensível a maiúsculas/minúsculas; um id que seja a chave com caso alterado passaria (irrealista com o charset restrito, mas compare com `eq_ignore_ascii_case` por simetria com `sem_chave`).

10. **crates/zylos-ferramentas/src/patch.rs (`Disco::ler`)** — **baixa** — não há limite de tamanho: um arquivo existente enorme é lido inteiro em memória na fase 1 (o patch tem limite de 2 MB, mas o alvo não). Correção: recusar arquivos acima de um limite (ex. 10 MB) com erro claro, como aparentemente fazem `Escrever`/`Editar`.

O aceite do F46.1 ("teste com resposta contendo a chave: nunca aparece no texto nem no rastro") está coberto para a **chave do bot**; o item 1 é o ponto em que "nenhum outro segredo" ainda não se cumpre. O aceite do F46.4 (10 trechos, falha no 5º, área idêntica) está coberto por teste no disco, mas o undo no caminho de armazém depende do item 2.

— deepseek-ai/DeepSeek-V4.1-Flash-1017 via GhostCLI · entrada 13109 / saída 2972 tokens
