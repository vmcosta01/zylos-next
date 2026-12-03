# Auditoria da proposta "Como o CÓRTEX auditava e orquestrava" (v1)

**Alvo:** `analises/cortex-auditoria-orquestracao-2026-12-02.md`, versão 1. **Auditor:** agente auditor contexto-zero, só leitura. **Data:** 2026-12-02. **Veredito:** MUDANCAS-NECESSARIAS. Registro condensado do relatório do auditor.

## Refutações principais

1. O juiz do caçador é o mesmo modelo do achador (`cacador-run.mjs:246`; `roteamento.mjs:379`).
2. O leitor do veredito (`cacador-spawn.mjs:79`) aceita caixa baixa, prosa antes do marcador e "CONFIRMADO".
3. Um achado fora do esquema derruba o lote inteiro (`parseAchados`).
4. `cacador-verify.mjs` não lê o relatório; roda antes dele (`cacador-run.mjs:226`).
5. A caça é semanal na prática (18 noites de 7 em 7 dias; `cadenciaMaxDias: 7`).
6. O hash do heldout fica num comando `validate` separado, não na avaliação.
7. O caçador não usa `chaveCanonica` nem oráculos; o único chamador dos oráculos (`auditar-isolado.mjs:842-843`) está quebrado.
8. Soma dos P0 errada.

## Furos

- O4 (mordida antes de aceitar teste) já existe: `promover` do #109 exige fail-to-pass (34.2).
- Histórico: 11 de 18 noites sem caça concluída; 13 de 19 partes sem teste; 5 achados confirmados e 0 derrubados; custo de US$ 1,04 a 1,51 nas noites com achado, contra teto diário de US$ 0,30 para toda a evolução.
- Exit 2 colide com o `clap`; o replay do #109 é hermético.
- O critério de "zera se muda" do `auditar-ciclo.mjs:74-82` compara arquivos diferentes.
- A escada de recuperação não está ligada em produção.
- "Trilha D" não existe em nenhum documento do repositório.
- Sobreposições não declaradas com C1, C3, C14, 25.1l, `LIMITE_REPETICAO` e `veto_on_refute`.

## Resolução (v2)

Todas as mudanças obrigatórias aplicadas: O4 retirado; trilha D declarada como proposta e posta como decisão do Victor; seção 1 reescrita com o comportamento real e o histórico; aceites refeitos para morder; deltas declarados contra o que já existe; mecanismos não ligados marcados; prioridades e somas corrigidas. Histórico conferido pelo gerador em `Documents/_CORTEX/cacada-noturna`.
