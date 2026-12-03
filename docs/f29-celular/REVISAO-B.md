# Revisão B — juiz gpt-6-astra (GhostCLI), lote B (29.B1–B6)

Pedido: `.ghost/entrada/revisao-b.md` (PLANO B, ameaças da SEGURANCA, lista de rotas e o diff do lote).
O segundo juiz (z-ai/glm-5.3) não devolveu resposta nesta rodada; o lote foi julgado por um modelo
diferente do autor, como pede o CONCEITOS-DESENVOLVIMENTO-IA.

Veredito do juiz: **reprovado**, por 1 achado crítico e 2 altos. Decisão sobre cada achado:

| # | Severidade | Achado | Decisão |
|---|---|---|---|
| 1 | Crítico | Chave TLS gravada sem restrição no Windows | **Corrigido.** `gravar_privado` chama `icacls /inheritance:r /grant:r <usuário>:F` no arquivo temporário antes do rename; falhou, apaga e devolve erro (a chave não fica gravada aberta). SEGURANCA §3 atualizada. |
| 2 | Alto | Trava de 10 erros é global, não por tenant | **Mantido, documentado.** O código errado não revela tenant, então não há a quem atribuir o erro; separar por tenant deixaria o atacante errar 10× por tenant. Só origem privada chega lá e o efeito é esperar 5 min. Nota em SEGURANCA S2. |
| 3 | Alto | Limite de 5/min por origem talvez não aplicado no pareamento | **Já atendido.** `so_celular` deixa `ROTA_PAREAR` passar sem token e `parear()` confere `st.limite.permitir(ip, …)` antes de tocar o banco (relay_api.rs); coberto por `pareamento_limite_por_ip` e pelo teste de origem pública. Limite por aparelho autenticado é do 29.D1, fora do lote B. |
| 4 | Médio | `unwrap_or_else(\|e\| match e {})` em porta.rs | **Sem mudança.** É a forma idiomática para `Infallible`; o próprio juiz a aceita. |
| 5 | Médio | Parser HTTP do E2E engole JSON ruim como `Null` | **Corrigido.** JSON ilegível agora vira erro do teste. |
| 6 | Baixo | `id_do_token` aceitava hex maiúsculo | **Corrigido.** Só `0-9a-f`; teste `token_so_aceita_hex_minusculo`. |

Aceite do PLANO segundo o juiz: B1, B3, B4, B5, B6 aceitos; B2 reprovado só pelo achado 2, tratado acima.
