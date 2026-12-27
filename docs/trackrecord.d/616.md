### 2026-12-27 — F91.1 e F91.2: resposta incompleta do DataJud e CNPJ com letras

- 91.1 ✅ Resposta do DataJud com `timed_out` ou parte falhada em `_shards` vira "consulta-incompleta", com a lista vazia ou não. O que veio aparece no relatório, mas nada é marcado como visto. Evidência: `resposta_incompleta_nao_grava_vistas` (servidor simulado) e três testes de leitura em `datajud.rs`; sem o conserto, o primeiro falha.
- 91.2 ✅ CNPJ com letras reconhecido em quatro lugares: máscara antes do modelo, varredura de saída, `EgressChecker` e textos livres dos bancos locais (`zylos-ponte`). Regra dos dígitos lida no manual da Receita (`manual-dv-cnpj.pdf`), com o exemplo oficial 12.ABC.345/01DE-35. Evidência: cinco testes que falham no código antigo.
- Processo em segredo usa a mesma máscara, então está coberto. O emissor de NFS-e (`nfse.rs`) ainda recusa CNPJ com letras, com erro claro: falta o leiaute novo, e não há vazamento.
- Limites: sem pontuação, 1 em cada 100 sequências quaisquer de 14 caracteres terminadas em dois números passa na conferência e é mascarada à toa; na volta o texto é o mesmo. CNPJ com letras cortado no fim do texto só é reconhecido com pontuação e em maiúsculas.
- Rascunho do GPT-6.3 Astra pela GhostCLI, acertado por Claude Opus 5.6. Passe de simplificação do GPT-6.3 Astra: nada a mudar. Revisão do Opus 5.5 e do Fable 5.2, dois pedidos cada: 24 achados conferidos no código. Dois viraram teste (tempo esgotado com registros; o que veio pela metade reaparece na consulta completa seguinte). Os outros não procedem ou já eram decisão registrada acima.

**Para a fila de merge:** depois que as linhas da F91 (#615) entrarem na tabela, 91.1 e 91.2 vão a ✅ e `docs/deriva/documentos-por-item.txt` ganha:

```
91.1 runbooks/rb-zylos-prazos-e-processos.md
91.2 runbooks/rb-zylos-risco-e-vazamento.md
```
